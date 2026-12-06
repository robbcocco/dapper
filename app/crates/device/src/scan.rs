//! Device scan (port of `device_scan.dart`): rebuilds album manifests from
//! files already on the device and reports cross-folder and intra-folder
//! duplicates.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use dapper_domain::{AppError, DeviceSettings, FilenameFormat, FolderStructure, LibraryReader, Result, Song};
use dapper_paths::{basename_without_extension, build_album_folder, render_filename_template, to_safe_filename};
use indexmap::IndexMap;
use serde::Serialize;

use crate::manifest::{AlbumManifest, ManifestSong, is_audio_file, read_manifest, update_manifest};
use crate::{PruneResult, TagSanitizeResult};

const PARTIAL_SUFFIX: &str = ".dapper-part";

/// Progress tick for long device operations (types.ts `ScanProgress`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub phase: String,
    pub done: u64,
    pub total: Option<u64>,
}

impl Progress {
    pub fn new(phase: impl Into<String>, done: u64, total: Option<u64>) -> Self {
        Self { phase: phase.into(), done, total }
    }
}

/// Runs blocking filesystem work from async code. On a multi-threaded tokio
/// runtime this uses `block_in_place` (so borrowed data and non-`'static`
/// callbacks are allowed); elsewhere it runs inline.
pub(crate) fn blocking<T>(f: impl FnOnce() -> T) -> T {
    match tokio::runtime::Handle::try_current() {
        Ok(h) if h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => tokio::task::block_in_place(f),
        _ => f(),
    }
}

/// A song id found in two or more album folders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceDuplicate {
    pub song_id: String,
    pub title: String,
    pub folder_paths: Vec<String>,
}

/// Several audio files sharing a track-number prefix in one folder.
/// `correct_filename` is a file whose title matches the manifest, if known;
/// `deletable_filenames` lists ONLY files whose titles are absent from the
/// manifest (deliberate deviation from Dart: multi-disc tracks in `Track`
/// format both belong to the manifest and are never marked deletable).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDuplicate {
    pub folder_path: String,
    pub filenames: Vec<String>,
    pub correct_filename: Option<String>,
    pub deletable_filenames: Vec<String>,
}

impl FileDuplicate {
    pub fn can_resolve(&self) -> bool {
        !self.deletable_filenames.is_empty()
    }

    /// Every filename not matched by the manifest; empty when unresolvable.
    pub fn deletable(&self) -> Vec<String> {
        self.deletable_filenames.clone()
    }
}

/// `DeviceScanResult` plus the optional prune / tag-clean results the caller
/// ran alongside it (types.ts `ScanReport`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub albums_scanned: u64,
    pub albums_matched: u64,
    pub songs_matched: u64,
    /// Distinct song ids on the device after the scan.
    pub songs_total: u64,
    pub manifest_duplicates: Vec<DeviceDuplicate>,
    pub file_duplicates: Vec<FileDuplicate>,
    pub prune: Option<PruneResult>,
    pub clean: Option<TagSanitizeResult>,
}

impl ScanReport {
    pub fn has_duplicates(&self) -> bool {
        !self.manifest_duplicates.is_empty() || !self.file_duplicates.is_empty()
    }

    pub fn without_file_duplicate(mut self, dup: &FileDuplicate) -> Self {
        self.file_duplicates.retain(|d| d != dup);
        self
    }
}

/// Scans the device: phase 1 rebuilds manifests for album folders (artist /
/// album layouts and custom) from the library, phase 2 walks the music root
/// for same-prefix files. Blocking filesystem work runs via `block_in_place`
/// on a multi-threaded runtime (inline otherwise). Albums whose songs fail to
/// load are skipped; a failing `all_albums` is returned as the error.
pub async fn scan_device(
    settings: &DeviceSettings,
    reader: &dyn LibraryReader,
    on_progress: impl FnMut(Progress),
) -> Result<ScanReport> {
    scan_device_cancellable(settings, reader, on_progress, &AtomicBool::new(false)).await
}

/// Like [`scan_device`], aborting promptly with [`AppError::Cancelled`] when
/// `cancelled` becomes `true`.
pub async fn scan_device_cancellable(
    settings: &DeviceSettings,
    reader: &dyn LibraryReader,
    mut on_progress: impl FnMut(Progress),
    cancelled: &AtomicBool,
) -> Result<ScanReport> {
    let mut song_folders: IndexMap<String, Vec<String>> = IndexMap::new();
    let mut song_titles: HashMap<String, String> = HashMap::new();
    let mut report = ScanReport::default();

    if !matches!(settings.folder_structure, FolderStructure::Flat | FolderStructure::ArtistOnly) {
        let mut track = |ms: &ManifestSong, folder: &str| {
            song_titles.entry(ms.id.clone()).or_insert_with(|| ms.title.clone());
            let folders = song_folders.entry(ms.id.clone()).or_default();
            if !folders.iter().any(|f| f == folder) {
                folders.push(folder.to_owned());
            }
        };
        on_progress(Progress::new("Loading albums…", 0, None));
        let albums = reader.all_albums().await?;
        let total = albums.len() as u64;
        on_progress(Progress::new("Scanning albums…", 0, Some(total)));
        for album in &albums {
            if cancelled.load(Ordering::Relaxed) {
                return Err(AppError::Cancelled);
            }
            report.albums_scanned += 1;
            if report.albums_scanned.is_multiple_of(50) {
                on_progress(Progress::new("Scanning albums…", report.albums_scanned, Some(total)));
            }
            let Some(folder) = build_album_folder(album.artist.as_deref(), &album.name, album.year, settings) else {
                continue;
            };
            let listing = blocking(|| {
                let path = Path::new(&folder);
                if !path.is_dir() {
                    return None;
                }
                let existing = read_manifest(path);
                let distinct_ids = existing
                    .as_ref()
                    .map_or(0, |m| m.songs.iter().map(|s| s.id.as_str()).collect::<HashSet<_>>().len())
                    as i64;
                if distinct_ids >= album.song_count {
                    return Some((existing, None, has_audio_file(path)));
                }
                let files = audio_basenames(path);
                let any = !files.is_empty();
                Some((existing, Some(files), any))
            });
            let Some((existing, audio_files, has_audio)) = listing else { continue };
            for ms in existing.iter().flat_map(|m| m.songs.iter()) {
                track(ms, &folder);
            }
            if !has_audio {
                continue;
            }
            report.albums_matched += 1;
            let Some(audio_files) = audio_files else {
                continue;
            };
            let existing_ids: HashSet<&str> =
                existing.iter().flat_map(|m| m.songs.iter().map(|s| s.id.as_str())).collect();
            on_progress(Progress::new(format!("Scanning \"{}\"…", album.name), report.albums_scanned, Some(total)));
            let Ok(songs) = reader.album_songs(&album.id).await else { continue };
            let mut new_entries = Vec::new();
            for song in &songs {
                if existing_ids.contains(song.id.as_str()) {
                    continue;
                }
                if audio_files.contains(&filename_without_ext(song, settings)) {
                    let ms = ManifestSong::for_song(song, None);
                    track(&ms, &folder);
                    new_entries.push(ms);
                }
            }
            if !new_entries.is_empty() {
                report.songs_matched += new_entries.len() as u64;
            }
            if (!new_entries.is_empty() || existing.as_ref().is_some_and(|m| m.expected_song_count != Some(album.song_count)))
                && let Err(e) = blocking(|| {
                    let count = album.song_count;
                    update_manifest(&folder, |current| {
                        let mut songs = current.map(|m| m.songs).unwrap_or_default();
                        let have: HashSet<String> = songs.iter().map(|s| s.id.clone()).collect();
                        for entry in new_entries {
                            if !have.contains(&entry.id) {
                                songs.push(entry);
                            }
                        }
                        Some(AlbumManifest { songs, expected_song_count: Some(count) })
                    })
                })
            {
                tracing::warn!("scan_device: manifest write in {folder} failed: {e}");
            }
        }
    }

    if cancelled.load(Ordering::Relaxed) {
        return Err(AppError::Cancelled);
    }

    report.songs_total = song_folders.len() as u64;
    report.manifest_duplicates = song_folders
        .into_iter()
        .filter(|(_, f)| f.len() > 1)
        .map(|(id, folder_paths)| DeviceDuplicate {
            title: song_titles.get(&id).cloned().unwrap_or_else(|| id.clone()),
            song_id: id,
            folder_paths,
        })
        .collect();

    on_progress(Progress::new("Checking for file duplicates…", 0, None));
    // Deliberate deviation from Dart: skip duplicate-prefix grouping for Flat
    // and ArtistOnly layouts (where unrelated albums share a directory and
    // track prefixes collide), while still cleaning leftover `.dapper-part`
    // files from interrupted atomic writes across all layouts.
    let check_dupes = !matches!(settings.folder_structure, FolderStructure::Flat | FolderStructure::ArtistOnly);
    report.file_duplicates = blocking(|| {
        let mut out = Vec::new();
        let mut dirs_scanned = 0u64;
        let root = settings.resolved_music_root();
        if Path::new(&root).is_dir() {
            collect_file_duplicates(
                Path::new(&root),
                &mut out,
                settings,
                check_dupes,
                &mut HashSet::new(),
                &mut dirs_scanned,
                &mut on_progress,
                cancelled,
            );
        }
        out
    });
    if cancelled.load(Ordering::Relaxed) {
        return Err(AppError::Cancelled);
    }
    Ok(report)
}

/// True if `folder` directly contains at least one regular audio file (following symlinks).
fn has_audio_file(folder: &Path) -> bool {
    let Ok(rd) = fs::read_dir(folder) else { return false };
    for entry in rd.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else { continue };
        let is_file = if ft.is_symlink() {
            fs::metadata(&path).is_ok_and(|m| m.is_file())
        } else {
            ft.is_file()
        };
        if is_file && is_audio_file(&path) {
            return true;
        }
    }
    false
}

/// Basenames (no extension) of regular audio files directly in `folder`.
fn audio_basenames(folder: &Path) -> HashSet<String> {
    sorted_entries(folder)
        .into_iter()
        .filter(|(p, ft)| ft.is_file() && is_audio_file(p))
        .map(|(p, _)| basename_without_extension(&p.to_string_lossy()))
        .collect()
}

/// Directory entries sorted by name for determinism. Like Dart's `listSync`
/// (and `count_audio_files`), links are followed: a symlink reports its
/// target's type; dangling links are dropped.
fn sorted_entries(dir: &Path) -> Vec<(std::path::PathBuf, fs::FileType)> {
    let mut v: Vec<_> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .filter_map(|e| {
                let path = e.path();
                let ft = match e.file_type().ok()? {
                    t if t.is_symlink() => fs::metadata(&path).ok()?.file_type(),
                    t => t,
                };
                Some((path, ft))
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// `visited` holds canonical directories already walked so symlinked
/// directory cycles terminate. Also removes leftover `.dapper-part` files.
#[allow(clippy::too_many_arguments)]
fn collect_file_duplicates(
    dir: &Path,
    out: &mut Vec<FileDuplicate>,
    settings: &DeviceSettings,
    check_dupes: bool,
    visited: &mut HashSet<std::path::PathBuf>,
    dirs_scanned: &mut u64,
    on_progress: &mut impl FnMut(Progress),
    cancelled: &AtomicBool,
) {
    if cancelled.load(Ordering::Relaxed) {
        return;
    }
    if !dir.canonicalize().is_ok_and(|c| visited.insert(c)) {
        return;
    }
    *dirs_scanned += 1;
    if (*dirs_scanned).is_multiple_of(25) {
        on_progress(Progress::new("Checking for file duplicates…", *dirs_scanned, None));
    }

    let mut groups: IndexMap<String, Vec<String>> = IndexMap::new();
    for (path, ft) in sorted_entries(dir) {
        if cancelled.load(Ordering::Relaxed) {
            return;
        }
        let name = file_name(&path);
        if ft.is_file() && name.ends_with(PARTIAL_SUFFIX) {
            let _ = fs::remove_file(&path);
            continue;
        }
        if check_dupes && ft.is_file() && is_audio_file(&path) {
            if let Some(prefix) = track_prefix(&basename_without_extension(&name)) {
                groups.entry(prefix.to_owned()).or_default().push(name);
            }
        } else if ft.is_dir() && !name.starts_with('.') {
            collect_file_duplicates(&path, out, settings, check_dupes, visited, dirs_scanned, on_progress, cancelled);
        }
    }

    let has_collision = groups.values().any(|f| f.len() >= 2);
    if !has_collision {
        return;
    }
    let manifest_titles: HashSet<String> = read_manifest(dir)
        .map(|m| m.songs.iter().map(|s| to_safe_filename(&s.title)).collect())
        .unwrap_or_default();

    for (_, filenames) in groups {
        if filenames.len() < 2 {
            continue;
        }
        let (correct, deletable_filenames) = if manifest_titles.is_empty() {
            (None, Vec::new())
        } else {
            let mut valid = Vec::new();
            let mut stale = Vec::new();
            for f in &filenames {
                let in_manifest = strip_track_prefix(&basename_without_extension(f), settings.filename_format)
                    .is_some_and(|t| manifest_titles.contains(t));
                if in_manifest {
                    valid.push(f.clone());
                } else {
                    stale.push(f.clone());
                }
            }
            // All files belong to manifest songs (e.g. multi-disc tracks in
            // `Track` format): not duplicates at all.
            if stale.is_empty() {
                continue;
            }
            if valid.is_empty() {
                (None, Vec::new())
            } else {
                (Some(valid[0].clone()), stale)
            }
        };
        out.push(FileDuplicate {
            folder_path: dir.to_string_lossy().into_owned(),
            filenames,
            correct_filename: correct,
            deletable_filenames,
        });
    }
}

fn leading_digits(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_digit).count()
}

/// Leading `\d+(-\d+)?` track prefix, e.g. "1-06" or "06".
fn track_prefix(name: &str) -> Option<&str> {
    let n = leading_digits(name);
    if n == 0 {
        return None;
    }
    let rest = &name[n..];
    let m = match rest.strip_prefix('-') {
        Some(r) if leading_digits(r) > 0 => n + 1 + leading_digits(r),
        _ => n,
    };
    Some(&name[..m])
}

/// Title portion after the format's track prefix; `None` if absent.
fn strip_track_prefix(name: &str, format: FilenameFormat) -> Option<&str> {
    match format {
        FilenameFormat::DiscTrack => {
            let a = leading_digits(name);
            if a == 0 {
                return None;
            }
            let r = name[a..].strip_prefix('-')?;
            let b = leading_digits(r);
            if b == 0 {
                return None;
            }
            r[b..].strip_prefix(" - ")
        }
        FilenameFormat::Track => {
            let a = leading_digits(name);
            if a == 0 {
                return None;
            }
            name[a..].strip_prefix(' ')
        }
        FilenameFormat::None | FilenameFormat::Custom => Some(name),
    }
}

/// Filename stem the transfer engine would have written for `song`.
fn filename_without_ext(song: &Song, settings: &DeviceSettings) -> String {
    let title = to_safe_filename(&song.title);
    if settings.filename_format == FilenameFormat::Custom {
        let safe = to_safe_filename(&render_filename_template(&settings.custom_filename_template, song));
        return if safe.is_empty() { title } else { safe };
    }
    let disc = song.disc_number.unwrap_or(1);
    let prefix = match (settings.filename_format, song.track) {
        (FilenameFormat::Track, Some(t)) => format!("{t:02}"),
        (FilenameFormat::DiscTrack, Some(t)) => format!("{disc}-{t:02}"),
        _ => String::new(),
    };
    let sep = if settings.filename_format == FilenameFormat::DiscTrack { " - " } else { " " };
    if prefix.is_empty() { title } else { format!("{prefix}{sep}{title}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::write_manifest;
    use crate::test_support::{FakeReader, album, song};

    fn settings(root: &Path) -> DeviceSettings {
        DeviceSettings::new(root.to_string_lossy())
    }

    #[test]
    fn prefixes() {
        assert_eq!(track_prefix("1-06 - X"), Some("1-06"));
        assert_eq!(track_prefix("06 X"), Some("06"));
        assert_eq!(track_prefix("1- X"), Some("1"));
        assert_eq!(track_prefix("X"), None);
        assert_eq!(strip_track_prefix("1-06 - Title", FilenameFormat::DiscTrack), Some("Title"));
        assert_eq!(strip_track_prefix("06 Title", FilenameFormat::Track), Some("Title"));
        assert_eq!(strip_track_prefix("Title", FilenameFormat::Track), None);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn rebuilds_manifest_and_finds_duplicates() {
        let tmp = tempfile::tempdir().unwrap();
        let s = settings(tmp.path());
        let dir = tmp.path().join("Art").join("Alb");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("1-01 - One.flac"), "x").unwrap();
        fs::write(dir.join("1-02 - Two.flac"), "x").unwrap();
        fs::write(dir.join("1-02 - Two (old).flac"), "x").unwrap();
        let mut a = album("al1", "Art", "Alb");
        a.song_count = 3;
        let mut s1 = song("s1", "One", "Art", "Alb");
        s1.track = Some(1);
        let mut s2 = song("s2", "Two", "Art", "Alb");
        s2.track = Some(2);
        let mut s3 = song("s3", "Three", "Art", "Alb");
        s3.track = Some(3);
        let reader = FakeReader { albums: vec![a], album_songs: [("al1".into(), vec![s1, s2, s3])].into(), ..Default::default() };

        let mut ticks = 0;
        let r = scan_device(&s, &reader, |_| ticks += 1).await.unwrap();
        assert!(ticks > 0);
        assert_eq!((r.albums_scanned, r.albums_matched, r.songs_matched, r.songs_total), (1, 1, 2, 2));
        let m = read_manifest(&dir).unwrap();
        assert_eq!(m.songs.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["s1", "s2"]);
        assert_eq!(m.expected_song_count, Some(3));
        assert_eq!(r.file_duplicates.len(), 1);
        let d = &r.file_duplicates[0];
        assert_eq!(d.correct_filename.as_deref(), Some("1-02 - Two.flac"));
        assert_eq!(d.deletable(), ["1-02 - Two (old).flac"]);

        let j = serde_json::to_value(&r).unwrap();
        assert!(j.get("manifestDuplicates").is_some() && j["prune"].is_null() && j["clean"].is_null());
    }

    #[tokio::test]
    async fn cross_folder_manifest_duplicates() {
        let tmp = tempfile::tempdir().unwrap();
        let s = settings(tmp.path());
        let mut albums = Vec::new();
        for name in ["A", "B"] {
            let dir = tmp.path().join("Art").join(name);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("x.mp3"), "x").unwrap();
            write_manifest(
                &dir,
                AlbumManifest {
                    songs: vec![ManifestSong::for_song(&song("dup", "Dup", "Art", name), None)],
                    expected_song_count: Some(1),
                },
            )
            .unwrap();
            let mut a = album(name, "Art", name);
            a.song_count = 1;
            albums.push(a);
        }
        let reader = FakeReader { albums, ..Default::default() };
        let r = scan_device(&s, &reader, |_| {}).await.unwrap();
        assert_eq!(r.manifest_duplicates.len(), 1);
        assert_eq!(r.manifest_duplicates[0].title, "Dup");
        assert_eq!(r.manifest_duplicates[0].folder_paths.len(), 2);
        assert_eq!(r.songs_total, 1);
    }

    // Links are followed like Dart's listSync; directory cycles terminate.
    #[cfg(unix)]
    #[tokio::test]
    async fn follows_symlinks_and_survives_cycles() {
        let tmp = tempfile::tempdir().unwrap();
        let s = settings(tmp.path());
        let store = tmp.path().join(".store");
        fs::create_dir_all(&store).unwrap();
        fs::write(store.join("1-01 - One.flac"), "x").unwrap();
        let dir = tmp.path().join("Art").join("Alb");
        fs::create_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink(store.join("1-01 - One.flac"), dir.join("1-01 - One.flac")).unwrap();
        fs::write(dir.join("1-01 - Dupe.flac"), "x").unwrap();
        std::os::unix::fs::symlink(tmp.path(), dir.join("loop")).unwrap();
        let mut a = album("al1", "Art", "Alb");
        a.song_count = 1;
        let mut s1 = song("s1", "One", "Art", "Alb");
        s1.track = Some(1);
        let reader = FakeReader { albums: vec![a], album_songs: [("al1".into(), vec![s1])].into(), ..Default::default() };
        let r = scan_device(&s, &reader, |_| {}).await.unwrap();
        assert_eq!((r.albums_matched, r.songs_matched), (1, 1));
        assert_eq!(r.file_duplicates.len(), 1);
        assert_eq!(r.file_duplicates[0].filenames.len(), 2);
    }

    #[tokio::test]
    async fn flat_and_artist_only_skip_file_duplicates_and_clean_partials() {
        for structure in [FolderStructure::Flat, FolderStructure::ArtistOnly] {
            let tmp = tempfile::tempdir().unwrap();
            let mut s = settings(tmp.path());
            s.folder_structure = structure;
            let target = if structure == FolderStructure::ArtistOnly {
                let d = tmp.path().join("Artist");
                fs::create_dir_all(&d).unwrap();
                d
            } else {
                tmp.path().to_path_buf()
            };
            fs::write(target.join("1-01 - Album A Track 1.flac"), "a").unwrap();
            fs::write(target.join("1-01 - Album B Track 1.flac"), "b").unwrap();
            fs::write(target.join(".1-02 - Partial.flac.dapper-part"), "p").unwrap();
            let r = scan_device(&s, &FakeReader::default(), |_| {}).await.unwrap();
            assert!(r.file_duplicates.is_empty(), "{structure:?} must not flag cross-album collisions");
            assert!(!target.join(".1-02 - Partial.flac.dapper-part").exists());
        }
    }

    #[tokio::test]
    async fn multi_disc_track_format_does_not_flag_valid_tracks_as_duplicates() {
        let tmp = tempfile::tempdir().unwrap();
        let mut s = settings(tmp.path());
        s.filename_format = FilenameFormat::Track;
        let dir = tmp.path().join("Art").join("DoubleAlbum");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("01 Intro.flac"), "d1").unwrap();
        fs::write(dir.join("01 Outro.flac"), "d2").unwrap();
        let mut s1 = song("s1", "Intro", "Art", "DoubleAlbum");
        s1.track = Some(1);
        s1.disc_number = Some(1);
        let mut s2 = song("s2", "Outro", "Art", "DoubleAlbum");
        s2.track = Some(1);
        s2.disc_number = Some(2);
        let mut a = album("al1", "Art", "DoubleAlbum");
        a.song_count = 2;
        let reader = FakeReader {
            albums: vec![a],
            album_songs: [("al1".into(), vec![s1, s2])].into(),
            ..Default::default()
        };
        let r = scan_device(&s, &reader, |_| {}).await.unwrap();
        assert!(r.file_duplicates.is_empty(), "both disc-1 and disc-2 tracks are in manifest");

        // Adding an extra stale file marks ONLY the stale file deletable.
        fs::write(dir.join("01 Stale.flac"), "old").unwrap();
        let r2 = scan_device(&s, &reader, |_| {}).await.unwrap();
        assert_eq!(r2.file_duplicates.len(), 1);
        assert_eq!(r2.file_duplicates[0].deletable(), vec!["01 Stale.flac"]);
    }

    #[tokio::test]
    async fn shared_album_folder_does_not_emit_duplicate_folder_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let s = settings(tmp.path());
        let dir = tmp.path().join("Art").join("Same");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("1-01 - One.flac"), "x").unwrap();
        write_manifest(
            &dir,
            AlbumManifest {
                songs: vec![ManifestSong::for_song(&song("s1", "One", "Art", "Same"), None)],
                expected_song_count: Some(1),
            },
        )
        .unwrap();
        // Two library albums resolving to the same folder (e.g. different years
        // under ArtistAlbum) must not produce duplicate folder_paths or false
        // cross-folder manifest duplicates.
        let mut a1 = album("al1", "Art", "Same");
        a1.year = Some(2000);
        a1.song_count = 1;
        let mut a2 = album("al2", "Art", "Same");
        a2.year = Some(2020);
        a2.song_count = 1;
        let reader = FakeReader { albums: vec![a1, a2], ..Default::default() };
        let r = scan_device(&s, &reader, |_| {}).await.unwrap();
        assert!(r.manifest_duplicates.is_empty(), "{:?}", r.manifest_duplicates);
        assert_eq!(r.songs_total, 1);
    }

    #[tokio::test]
    async fn cancellable_scan_aborts_promptly() {
        let tmp = tempfile::tempdir().unwrap();
        let s = settings(tmp.path());
        let reader = FakeReader { albums: vec![album("a1", "Art", "Alb")], ..Default::default() };
        let cancelled = AtomicBool::new(true);
        let err = scan_device_cancellable(&s, &reader, |_| {}, &cancelled).await.unwrap_err();
        assert!(matches!(err, AppError::Cancelled), "expected Cancelled, got {err:?}");
    }
}
