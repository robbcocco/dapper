use std::path::Path;

use dapper_domain::{AppError, Result};
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio_util::sync::CancellationToken;

use crate::http::net_err;
use crate::subsonic_client::classify_subsonic_error;

const WRITE_BUFFER: usize = 256 * 1024;

fn is_envelope_content_type(resp: &reqwest::Response) -> bool {
    resp.headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|ct| ct.split(';').next().unwrap_or("").trim().to_ascii_lowercase())
        .is_some_and(|mime| matches!(mime.as_str(), "application/json" | "text/xml" | "application/xml"))
}

/// Streams `url` into `dest` (created/truncated) chunk by chunk, never holding
/// the body in memory. `on_progress(received, total)` fires after every chunk;
/// `total` is the server's Content-Length when known. On failure or
/// cancellation the partial file is removed (Dio's `deleteOnError`).
/// HTTP 401/403 → `AppError::Auth`; other non-2xx → `AppError::Network`.
pub async fn download_to_file(
    http: &reqwest::Client,
    url: &str,
    dest: &Path,
    mut on_progress: impl FnMut(u64, Option<u64>),
    cancel: CancellationToken,
) -> Result<u64> {
    let mut created = false;
    let result = async {
        let mut resp = tokio::select! {
            _ = cancel.cancelled() => return Err(AppError::Cancelled),
            r = http.get(url).send() => r.map_err(net_err)?,
        };
        let status = resp.status();
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(AppError::Auth);
        }
        if !status.is_success() {
            return Err(AppError::Network(format!(
                "Download failed: HTTP {}",
                status.as_u16()
            )));
        }
        // Navidrome answers download/stream errors with HTTP 200 and a JSON or
        // XML Subsonic envelope; classify before creating the destination file.
        if is_envelope_content_type(&resp) {
            let body = tokio::select! {
                _ = cancel.cancelled() => return Err(AppError::Cancelled),
                b = resp.bytes() => b.map_err(net_err)?,
            };
            return Err(classify_subsonic_error(&body).unwrap_or_else(|| AppError::Subsonic {
                message: "Unexpected error response from server".into(),
                code: 0,
            }));
        }
        let total = resp.content_length();
        let file = tokio::fs::File::create(dest).await?;
        created = true;
        let mut out = BufWriter::with_capacity(WRITE_BUFFER, file);
        let mut received = 0u64;
        loop {
            let chunk = tokio::select! {
                _ = cancel.cancelled() => return Err(AppError::Cancelled),
                c = resp.chunk() => c.map_err(net_err)?,
            };
            let Some(chunk) = chunk else { break };
            out.write_all(&chunk).await?;
            received += chunk.len() as u64;
            on_progress(received, total);
        }
        out.flush().await?;
        Ok(received)
    }
    .await;
    if result.is_err() && created {
        match tokio::fs::remove_file(dest).await {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                tracing::warn!(path = %dest.display(), error = %e, "could not remove partial download")
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn streams_body_to_file_with_progress() {
        let server = MockServer::start().await;
        let body: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        Mock::given(method("GET"))
            .and(path("/f"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("out.bin");
        let mut last = (0, None);
        let n = download_to_file(
            &reqwest::Client::new(),
            &format!("{}/f", server.uri()),
            &dest,
            |r, t| last = (r, t),
            CancellationToken::new(),
        )
        .await
        .unwrap();
        assert_eq!(n, body.len() as u64);
        assert_eq!(last, (body.len() as u64, Some(body.len() as u64)));
        assert_eq!(std::fs::read(&dest).unwrap(), body);
    }

    #[tokio::test]
    async fn cancelled_and_failed_downloads_leave_no_file() {
        let server = MockServer::start().await;
        Mock::given(path("/ok"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![1u8; 10]))
            .mount(&server)
            .await;
        Mock::given(path("/gone"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        Mock::given(path("/auth"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&server)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("x");
        let http = reqwest::Client::new();

        let token = CancellationToken::new();
        token.cancel();
        let r = download_to_file(
            &http,
            &format!("{}/ok", server.uri()),
            &dest,
            |_, _| {},
            token,
        )
        .await;
        assert_eq!(r, Err(AppError::Cancelled));
        assert!(!dest.exists());

        let r = download_to_file(
            &http,
            &format!("{}/gone", server.uri()),
            &dest,
            |_, _| {},
            CancellationToken::new(),
        )
        .await;
        assert!(matches!(r, Err(AppError::Network(_))));
        assert!(!dest.exists());

        let r = download_to_file(
            &http,
            &format!("{}/auth", server.uri()),
            &dest,
            |_, _| {},
            CancellationToken::new(),
        )
        .await;
        assert_eq!(r, Err(AppError::Auth));
    }

    #[tokio::test]
    async fn http_200_subsonic_error_envelope_fails_without_writing_file() {
        let server = MockServer::start().await;
        Mock::given(path("/missing"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"{"subsonic-response":{"status":"failed","error":{"code":70,"message":"Song not found"}}}"#,
                "application/json; charset=utf-8",
            ))
            .mount(&server)
            .await;
        Mock::given(path("/bad-auth"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"{"subsonic-response":{"status":"failed","error":{"code":40,"message":"Wrong username or password"}}}"#,
                "application/json",
            ))
            .mount(&server)
            .await;
        Mock::given(path("/xml-fail"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"<subsonic-response status="failed"><error code="70" message="Data not found"/></subsonic-response>"#,
                "text/xml; charset=utf-8",
            ))
            .mount(&server)
            .await;

        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("track.flac");
        let http = reqwest::Client::new();

        let r = download_to_file(&http, &format!("{}/missing", server.uri()), &dest, |_, _| {}, CancellationToken::new()).await;
        assert_eq!(r, Err(AppError::Subsonic { message: "Song not found".into(), code: 70 }));
        assert!(!dest.exists());

        let r = download_to_file(&http, &format!("{}/bad-auth", server.uri()), &dest, |_, _| {}, CancellationToken::new()).await;
        assert_eq!(r, Err(AppError::Auth));
        assert!(!dest.exists());

        let r = download_to_file(&http, &format!("{}/xml-fail", server.uri()), &dest, |_, _| {}, CancellationToken::new()).await;
        assert_eq!(r, Err(AppError::Subsonic { message: "Data not found".into(), code: 70 }));
        assert!(!dest.exists());
    }
}
