//! Device prune (port of `device_prune.dart`): deletes files whose song ids
//! are no longer in the library and rewrites each album manifest.
//!
//! Deliberate deviations from Dart for data safety:
//! - Aborts when `all_song_ids()` is empty (unreachable / unsupported search3).
//! - Skips album folders where *no* manifest id is known to the current server
//!   (protects music synced from another server, e.g. after trying demo).
//! - Restricts the legacy title fallback to entries with `filename.is_none()`
//!   and only deletes when exactly one non-kept audio file matches the title.
//! - Serialises manifest rewrites with `update_manifest` (per-folder lock).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use dapper_domain::{AppError, DeviceSettings, FolderStructure, LibraryReader, Result};
use dapper_paths::{basename_without_extension, to_safe_filename};
use serde::Serialize;

use crate::manifest::{AlbumManifest, ManifestSong, is_audio_file, read_manifest, update_manifest};
use crate::scan::{Progress, blocking};

/// types.ts `PruneResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PruneResult {
    /// Only songs whose file was actually deleted.
    pub songs_removed: u64,
    pub bytes_freed: u64,
    /// Album folders skipped because none of their manifest ids matched the
    /// active server (likely synced from another server).
    pub skipped_unknown_folders: u64,
    pub errors: Vec<String>,
}

/// Dry-run counts returned before the user confirms a prune (types.ts `PrunePreview`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrunePreview {
    pub total_songs: u64,
    pub songs_to_remove: u64,
    pub bytes_to_free: u64,
    pub skipped_unknown_folders: u64,
    /// True when more than half of the device's tracked songs would be removed.
    pub high_removal_ratio: bool,
}

/// Dry-run preview of [`prune_device`]: counts removable orphans and bytes
/// without deleting anything or modifying manifests.
pub async fn preview_prune_device(
    settings: &DeviceSettings,
    reader: &dyn LibraryReader,
) -> Result<PrunePreview> {
    if matches!(settings.folder_structure, FolderStructure::Flat | FolderStructure::ArtistOnly) {
        return Ok(PrunePreview::default());
    }
    let ids = reader.all_song_ids().await?;
    if ids.is_empty() {
        return Err(AppError::Other(
            "Refusing to prune: the server library returned 0 songs.".into(),
        ));
    }
    Ok(blocking(|| preview_prune_folders(Path::new(&settings.resolved_music_root()), &ids)))
}

/// Blocking dry-run walk over `root/<artist>/<album>`.
pub fn preview_prune_folders(root: &Path, library_ids: &HashSet<String>) -> PrunePreview {
    let mut preview = PrunePreview::default();
    if library_ids.is_empty() || !root.is_dir() {
        return preview;
    }
    for artist in subdirs(root) {
        for album in subdirs(&artist) {
            let Some(manifest) = read_manifest(&album) else { continue };
            if manifest.songs.is_empty() {
                continue;
            }
            preview.total_songs += manifest.songs.len() as u64;
            let (keep, orphans): (Vec<_>, Vec<_>) =
                manifest.songs.iter().cloned().partition(|s| library_ids.contains(&s.id));
            if orphans.is_empty() {
                continue;
            }
            if keep.is_empty() {
                preview.skipped_unknown_folders += 1;
                continue;
            }
            let keep_filenames: HashSet<&str> = keep.iter().filter_map(|s| s.filename.as_deref()).collect();
            let mut audio_files: Option<Vec<PathBuf>> = None;
            for orphan in &orphans {
                if let Some(t) = resolve_orphan_file(&album, orphan, &keep_filenames, &mut audio_files)
                    && let Ok(meta) = fs::metadata(&t)
                {
                    preview.songs_to_remove += 1;
                    preview.bytes_to_free += meta.len();
                }
            }
        }
    }
    preview.high_removal_ratio =
        preview.total_songs > 0 && preview.songs_to_remove * 2 > preview.total_songs;
    preview
}

/// Removes orphaned songs from `<root>/<artist>/<album>` folders. No-op for
/// flat and artist-only layouts (no per-album manifests). Fetches the library
/// ids, then does the blocking walk via `block_in_place` on a multi-threaded
/// runtime (inline otherwise).
pub async fn prune_device(
    settings: &DeviceSettings,
    reader: &dyn LibraryReader,
    mut on_progress: impl FnMut(Progress),
) -> Result<PruneResult> {
    if matches!(settings.folder_structure, FolderStructure::Flat | FolderStructure::ArtistOnly) {
        return Ok(PruneResult::default());
    }
    on_progress(Progress::new("Loading library…", 0, None));
    let ids = reader.all_song_ids().await?;
    if ids.is_empty() {
        return Err(AppError::Other(
            "Refusing to prune: the server library returned 0 songs.".into(),
        ));
    }
    on_progress(Progress::new(format!("Loaded {} songs from library…", ids.len()), 0, None));
    Ok(blocking(|| prune_folders(Path::new(&settings.resolved_music_root()), &ids, on_progress)))
}

/// Blocking walk of `root/<artist>/<album>` pruning manifest orphans.
pub fn prune_folders(root: &Path, library_ids: &HashSet<String>, mut on_progress: impl FnMut(Progress)) -> PruneResult {
    let mut result = PruneResult::default();
    if library_ids.is_empty() || !root.is_dir() {
        return result;
    }
    on_progress(Progress::new("Scanning device…", 0, None));
    let mut done = 0;
    for artist in subdirs(root) {
        for album in subdirs(&artist) {
            done += 1;
            let name = album.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            on_progress(Progress::new(format!("Checking {name}…"), done, None));
            prune_folder(&album, library_ids, &mut result);
        }
    }
    result
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok()).filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Resolves the on-disk file for an orphan manifest entry.
/// - When `orphan.filename` is recorded, only that bare filename in `folder`
///   is eligible (never falls back to title matching, which could hit a kept
///   disc-2 track with the same title).
/// - When `orphan.filename` is `None` (legacy manifest), matches by exact
///   title portion only when *exactly one* non-kept audio file matches.
fn resolve_orphan_file(
    folder: &Path,
    orphan: &ManifestSong,
    keep_filenames: &HashSet<&str>,
    audio_files: &mut Option<Vec<PathBuf>>,
) -> Option<PathBuf> {
    if let Some(recorded) = orphan.filename.as_deref() {
        return Some(recorded)
            .filter(|f| Path::new(f).file_name().is_some_and(|n| n == *f) && !keep_filenames.contains(f))
            .map(|f| folder.join(f))
            .filter(|c| c.is_file());
    }

    let safe_title = to_safe_filename(&orphan.title);
    if safe_title.is_empty() {
        return None;
    }
    let files = audio_files.get_or_insert_with(|| {
        let mut v: Vec<PathBuf> = fs::read_dir(folder)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                    .map(|e| e.path())
                    .filter(|p| is_audio_file(p))
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    });
    let mut matches = files.iter().filter(|f| {
        let name = f.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
        !keep_filenames.contains(name.as_ref())
            && title_portion(&basename_without_extension(&name)) == safe_title
    });
    let first = matches.next()?;
    // Skip ambiguous multi-candidate matches (e.g. multi-disc identical title).
    if matches.next().is_some() {
        return None;
    }
    Some(first.clone())
}

fn prune_folder(folder: &Path, library_ids: &HashSet<String>, result: &mut PruneResult) {
    let Some(manifest) = read_manifest(folder) else { return };
    if manifest.songs.is_empty() {
        return;
    }
    let (keep, orphans): (Vec<_>, Vec<_>) = manifest.songs.iter().cloned().partition(|s| library_ids.contains(&s.id));
    if orphans.is_empty() {
        return;
    }
    // Skip folders where not a single manifest id is known to this server:
    // protects music synced from a different server.
    if keep.is_empty() {
        result.skipped_unknown_folders += 1;
        return;
    }
    // Files belonging to kept songs are never deleted by the title fallback.
    let keep_filenames: HashSet<&str> = keep.iter().filter_map(|s| s.filename.as_deref()).collect();

    // Listing cached so the title fallback stays O(files), not O(orphans × files).
    let mut audio_files: Option<Vec<PathBuf>> = None;

    for orphan in &orphans {
        let target = resolve_orphan_file(folder, orphan, &keep_filenames, &mut audio_files);

        // Count only files actually deleted from disk.
        if let Some(t) = target.filter(|t| t.is_file()) {
            let res = fs::metadata(&t).and_then(|m| {
                fs::remove_file(&t)?;
                Ok(m.len())
            });
            match res {
                Ok(len) => {
                    result.bytes_freed += len;
                    result.songs_removed += 1;
                }
                Err(e) => result.errors.push(format!("{}: {e}", t.file_name().unwrap_or_default().to_string_lossy())),
            }
        }
    }

    // Preserve expectedSongCount and any entries written concurrently since read.
    let orphan_ids: HashSet<String> = orphans.into_iter().map(|s| s.id).collect();
    if let Err(e) = update_manifest(folder, |current| {
        let current = current?;
        let songs = current.songs.into_iter().filter(|s| !orphan_ids.contains(&s.id)).collect();
        Some(AlbumManifest { songs, expected_song_count: current.expected_song_count })
    }) {
        result.errors.push(format!("{}: {e}", crate::MANIFEST_FILENAME));
    }
}

/// Strips a leading "06 ", "06 - " or "1-06 - " prefix.
fn title_portion(base: &str) -> &str {
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    let a = digits(base);
    if a == 0 {
        return base;
    }
    let mut i = a;
    if let Some(r) = base[i..].strip_prefix('-') {
        let b = digits(r);
        if b > 0 {
            i += 1 + b;
        }
    }
    let rest = &base[i..];
    rest.strip_prefix(" - ").or_else(|| rest.strip_prefix(' ')).unwrap_or(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{ManifestSong, write_manifest};
    use crate::test_support::FakeReader;

    fn ms(id: &str, title: &str) -> ManifestSong {
        ManifestSong { id: id.into(), title: title.into(), artist: None, album: None, filename: None }
    }

    #[test]
    fn title_portions() {
        assert_eq!(title_portion("06 Live"), "Live");
        assert_eq!(title_portion("06 - Live"), "Live");
        assert_eq!(title_portion("1-06 - Live"), "Live");
        assert_eq!(title_portion("1999"), "1999");
        assert_eq!(title_portion("Live"), "Live");
    }

    // Port of test/application/device_prune_test.dart.
    #[tokio::test]
    async fn title_fallback_never_deletes_kept_song_containing_orphan_title() {
        let tmp = tempfile::tempdir().unwrap();
        let album = tmp.path().join("Artist").join("Album");
        fs::create_dir_all(&album).unwrap();
        let orphan = album.join("Live.flac");
        let kept = album.join("Live at Wembley.flac");
        fs::write(&orphan, "x").unwrap();
        fs::write(&kept, "xy").unwrap();
        write_manifest(
            &album,
            AlbumManifest { songs: vec![ms("orphan", "Live"), ms("keep", "Live at Wembley")], expected_song_count: Some(2) },
        )
        .unwrap();

        let settings = DeviceSettings::new(tmp.path().to_string_lossy());
        let reader = FakeReader { song_ids: ["keep".to_string()].into(), ..Default::default() };
        let r = prune_device(&settings, &reader, |_| {}).await.unwrap();

        assert!(kept.exists(), "kept file must survive");
        assert!(!orphan.exists(), "orphan file removed");
        assert_eq!(r.songs_removed, 1);
        assert_eq!(r.bytes_freed, 1);

        let bytes = fs::read(album.join(crate::MANIFEST_FILENAME)).unwrap();
        let after = AlbumManifest::parse(&bytes).unwrap();
        assert_eq!(after.songs.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["keep"]);
        assert_eq!(after.expected_song_count, Some(2));
    }

    #[tokio::test]
    async fn missing_files_and_recorded_filenames() {
        let tmp = tempfile::tempdir().unwrap();
        let album = tmp.path().join("A").join("B");
        fs::create_dir_all(&album).unwrap();
        fs::write(album.join("01 X.mp3"), "abc").unwrap();
        fs::write(album.join("02 Keep.mp3"), "keep").unwrap();
        let mut a = ms("a", "Whatever");
        a.filename = Some("01 X.mp3".into());
        let mut keep = ms("keep", "Keep");
        keep.filename = Some("02 Keep.mp3".into());
        write_manifest(&album, AlbumManifest { songs: vec![a, ms("gone", "Gone"), keep], expected_song_count: None }).unwrap();
        let settings = DeviceSettings::new(tmp.path().to_string_lossy());
        let reader = FakeReader { song_ids: ["keep".to_string()].into(), ..Default::default() };
        let r = prune_device(&settings, &reader, |_| {}).await.unwrap();
        assert_eq!((r.songs_removed, r.bytes_freed), (1, 3));
        assert!(!album.join("01 X.mp3").exists());
        assert!(album.join("02 Keep.mp3").exists());
    }

    #[tokio::test]
    async fn recorded_filename_must_be_bare_and_not_kept_and_never_falls_back_to_title() {
        let tmp = tempfile::tempdir().unwrap();
        let album = tmp.path().join("A").join("B");
        fs::create_dir_all(&album).unwrap();
        let outside = tmp.path().join("A").join("victim.mp3");
        fs::write(&outside, "v").unwrap();
        fs::write(album.join("kept.mp3"), "k").unwrap();
        fs::write(album.join("2-01 - Same Title.mp3"), "disc2").unwrap();
        let mut escape = ms("o1", "No Match");
        escape.filename = Some("../victim.mp3".into());
        let mut steal = ms("o2", "Also No Match");
        steal.filename = Some("kept.mp3".into());
        // Orphan had a recorded filename that is already gone; must NOT fall
        // back to deleting the disc-2 file that shares the same title.
        let mut missing_rec = ms("o3", "Same Title");
        missing_rec.filename = Some("1-01 - Same Title.mp3".into());
        let mut keep = ms("keep", "Kept");
        keep.filename = Some("kept.mp3".into());
        write_manifest(
            &album,
            AlbumManifest { songs: vec![escape, steal, missing_rec, keep], expected_song_count: None },
        )
        .unwrap();
        let settings = DeviceSettings::new(tmp.path().to_string_lossy());
        let reader = FakeReader { song_ids: ["keep".to_string()].into(), ..Default::default() };
        let r = prune_device(&settings, &reader, |_| {}).await.unwrap();
        assert_eq!(r.songs_removed, 0);
        assert!(outside.exists() && album.join("kept.mp3").exists() && album.join("2-01 - Same Title.mp3").exists());
    }

    #[tokio::test]
    async fn aborts_on_empty_library_and_skips_other_server_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let album = tmp.path().join("A").join("B");
        fs::create_dir_all(&album).unwrap();
        fs::write(album.join("1-01 - Track.mp3"), "abc").unwrap();
        let mut s = ms("other-server-id", "Track");
        s.filename = Some("1-01 - Track.mp3".into());
        write_manifest(&album, AlbumManifest { songs: vec![s], expected_song_count: Some(1) }).unwrap();

        let settings = DeviceSettings::new(tmp.path().to_string_lossy());
        // Empty library_ids must error and delete nothing.
        assert!(prune_device(&settings, &FakeReader::default(), |_| {}).await.is_err());
        assert!(album.join("1-01 - Track.mp3").exists());

        // Non-empty library from another server skips folders with 0 known ids.
        let other_server = FakeReader { song_ids: ["unrelated-id".to_string()].into(), ..Default::default() };
        let preview = preview_prune_device(&settings, &other_server).await.unwrap();
        assert_eq!(preview.songs_to_remove, 0);
        assert_eq!(preview.skipped_unknown_folders, 1);

        let r = prune_device(&settings, &other_server, |_| {}).await.unwrap();
        assert_eq!(r.songs_removed, 0);
        assert_eq!(r.skipped_unknown_folders, 1);
        assert!(album.join("1-01 - Track.mp3").exists());
    }

    #[tokio::test]
    async fn title_fallback_skips_ambiguous_multi_candidates() {
        let tmp = tempfile::tempdir().unwrap();
        let album = tmp.path().join("A").join("B");
        fs::create_dir_all(&album).unwrap();
        fs::write(album.join("1-01 - Intro.flac"), "a").unwrap();
        fs::write(album.join("2-01 - Intro.flac"), "b").unwrap();
        fs::write(album.join("1-02 - Keep.flac"), "c").unwrap();
        write_manifest(
            &album,
            AlbumManifest { songs: vec![ms("orphan", "Intro"), ms("keep", "Keep")], expected_song_count: Some(2) },
        )
        .unwrap();
        let settings = DeviceSettings::new(tmp.path().to_string_lossy());
        let reader = FakeReader { song_ids: ["keep".to_string()].into(), ..Default::default() };
        let r = prune_device(&settings, &reader, |_| {}).await.unwrap();
        assert_eq!(r.songs_removed, 0);
        assert!(album.join("1-01 - Intro.flac").exists());
        assert!(album.join("2-01 - Intro.flac").exists());
    }

    #[tokio::test]
    async fn flat_is_noop() {
        let mut settings = DeviceSettings::new("/nonexistent");
        settings.folder_structure = FolderStructure::Flat;
        assert_eq!(prune_device(&settings, &FakeReader::default(), |_| {}).await.unwrap(), PruneResult::default());
    }
}
