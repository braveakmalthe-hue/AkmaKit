use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use url::Url;

use crate::core::cancellation::CancellationToken;
use crate::core::checksum::{verify_file_sha256, ChecksumVerification, Sha256Checksum};
use crate::core::error::{AppError, AppResult, ErrorCategory};
use crate::core::filesystem::StagedFile;
use crate::core::progress::{ProgressReporter, ProgressUpdate};

const DOWNLOAD_OPERATION: &str = "download";

fn cancelled_error() -> AppError {
    AppError::cancellation("Download was cancelled.")
}

fn report_stop(
    progress: &dyn ProgressReporter,
    error: &AppError,
    downloaded: u64,
    total: Option<u64>,
) {
    if error.category() == ErrorCategory::Cancellation {
        progress.report(ProgressUpdate::cancelled(
            DOWNLOAD_OPERATION,
            downloaded,
            total,
        ));
    } else {
        progress.report(ProgressUpdate::failed(
            DOWNLOAD_OPERATION,
            downloaded,
            total,
        ));
    }
}

/// Validate a download URL and reject unsupported schemes or embedded credentials.
pub fn validate_download_url(raw: &str) -> AppResult<Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed != raw {
        return Err(AppError::validation(
            "invalid_url",
            "Download URL must not be empty or contain surrounding whitespace.",
        ));
    }

    let mut url = Url::parse(raw)
        .map_err(|_| AppError::validation("invalid_url", "Download URL is not valid."))?;

    match url.scheme() {
        "http" | "https" => {}
        scheme => {
            return Err(AppError::validation(
                "unsupported_url_scheme",
                format!(
                    "Download URL uses unsupported scheme '{scheme}'. Only http and https are allowed."
                ),
            ));
        }
    }

    if url.host_str().is_none() {
        return Err(AppError::validation(
            "invalid_url",
            "Download URL must include a host.",
        ));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AppError::validation(
            "invalid_url",
            "Download URL must not contain credentials.",
        ));
    }

    url.set_fragment(None);
    Ok(url)
}

/// Return a URL string safe for logs: no credentials, query, or fragment.
pub fn sanitized_url(url: &Url) -> String {
    let host = url.host_str().unwrap_or("<unknown>");
    let port = url
        .port()
        .map(|port| format!(":{port}"))
        .unwrap_or_default();
    format!("{}://{host}{port}{}", url.scheme(), url.path())
}

/// Parameters for one download operation.
#[derive(Debug, Clone)]
pub struct DownloadRequest {
    pub url: String,
    pub destination: PathBuf,
    pub expected_sha256: Option<Sha256Checksum>,
    pub timeout: Option<Duration>,
}

impl DownloadRequest {
    pub fn new(url: impl Into<String>, destination: impl Into<PathBuf>) -> Self {
        Self {
            url: url.into(),
            destination: destination.into(),
            expected_sha256: None,
            timeout: None,
        }
    }

    /// Provide a trusted expected checksum. The result is verified only when this is set.
    pub fn with_expected_sha256(mut self, checksum: Sha256Checksum) -> Self {
        self.expected_sha256 = Some(checksum);
        self
    }

    /// Apply a total request timeout for this download.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
}

/// Result of a completed download and optional integrity verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadOutcome {
    pub destination: String,
    pub bytes_downloaded: u64,
    pub total_bytes: Option<u64>,
    pub verification: Option<ChecksumVerification>,
    pub verified: bool,
}

async fn cancellable<T, F>(future: F, cancellation: Option<&CancellationToken>) -> AppResult<T>
where
    F: std::future::Future<Output = AppResult<T>>,
{
    match cancellation {
        Some(token) => {
            tokio::select! {
                biased;
                _ = token.cancelled() => Err(cancelled_error()),
                result = future => result,
            }
        }
        None => future.await,
    }
}

/// Asynchronous streaming download service.
pub struct DownloadService {
    client: reqwest::Client,
}

impl DownloadService {
    pub fn new() -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("AkmaKit/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(30))
            .build()
            .map_err(AppError::from)?;
        Ok(Self { client })
    }

    pub fn with_client(client: reqwest::Client) -> Self {
        Self { client }
    }

    /// Stream a URL to a new destination file.
    ///
    /// The download uses a staged temporary file in the destination directory. The staged
    /// file is deleted on failure, cancellation, or checksum mismatch. The destination is
    /// never overwritten.
    pub async fn download(
        &self,
        request: &DownloadRequest,
        cancellation: Option<&CancellationToken>,
        progress: &dyn ProgressReporter,
    ) -> AppResult<DownloadOutcome> {
        let url = validate_download_url(&request.url)?;
        if cancellation.is_some_and(CancellationToken::is_cancelled) {
            return Err(cancelled_error());
        }

        let destination = request.destination.as_path();
        if destination.as_os_str().is_empty() {
            return Err(AppError::validation(
                "invalid_destination",
                "Download destination must not be empty.",
            ));
        }

        match std::fs::symlink_metadata(destination) {
            Ok(_) => {
                return Err(AppError::filesystem(
                    "destination_exists",
                    format!(
                        "Destination already exists and will not be overwritten: {}",
                        destination.display()
                    ),
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(AppError::from_io(
                    format!("Could not check destination {}", destination.display()),
                    error,
                ));
            }
        }

        let mut staged = StagedFile::create(destination)?;
        let std_file = staged.take_file()?;
        let mut file = tokio::fs::File::from_std(std_file);

        let mut builder = self.client.get(url.clone());
        if let Some(timeout) = request.timeout {
            builder = builder.timeout(timeout);
        }

        let mut response = cancellable(
            async { builder.send().await.map_err(AppError::from) },
            cancellation,
        )
        .await?;

        if !response.status().is_success() {
            return Err(AppError::network(
                "http_status_error",
                format!(
                    "Download server returned HTTP {}.",
                    response.status().as_u16()
                ),
            ));
        }

        let total_bytes = response.content_length();
        progress.report(ProgressUpdate::started(DOWNLOAD_OPERATION, total_bytes));

        let mut downloaded: u64 = 0;
        loop {
            let chunk_result = cancellable(
                async { response.chunk().await.map_err(AppError::from) },
                cancellation,
            )
            .await;

            let chunk = match chunk_result {
                Ok(Some(chunk)) => chunk,
                Ok(None) => break,
                Err(error) => {
                    report_stop(progress, &error, downloaded, total_bytes);
                    return Err(error);
                }
            };

            if chunk.is_empty() {
                continue;
            }

            downloaded = downloaded.saturating_add(chunk.len() as u64);
            if let Some(total) = total_bytes {
                if downloaded > total {
                    let error = AppError::network(
                        "download_size_mismatch",
                        "Downloaded more bytes than the server announced.",
                    );
                    report_stop(progress, &error, downloaded, total_bytes);
                    return Err(error);
                }
            }

            file.write_all(&chunk).await.map_err(|error| {
                AppError::from_io("Could not write temporary download file", error)
            })?;
            progress.report(ProgressUpdate::progress(
                DOWNLOAD_OPERATION,
                downloaded,
                total_bytes,
            ));
        }

        if let Some(total) = total_bytes {
            if downloaded != total {
                let error = AppError::network(
                    "download_incomplete",
                    format!("Download ended early: received {downloaded} of {total} bytes."),
                );
                report_stop(progress, &error, downloaded, total_bytes);
                return Err(error);
            }
        }

        file.flush()
            .await
            .map_err(|error| AppError::from_io("Could not flush temporary download file", error))?;
        file.sync_all()
            .await
            .map_err(|error| AppError::from_io("Could not sync temporary download file", error))?;
        drop(file);

        let verification = match &request.expected_sha256 {
            Some(expected) => {
                let expected = expected.clone();
                let staged_path = staged.path().to_path_buf();
                match tokio::task::spawn_blocking(move || {
                    verify_file_sha256(&staged_path, &expected)
                })
                .await
                {
                    Ok(result) => match result {
                        Ok(verification) => Some(verification),
                        Err(error) => {
                            report_stop(progress, &error, downloaded, total_bytes);
                            return Err(error);
                        }
                    },
                    Err(error) => {
                        let error = AppError::internal(format!(
                            "Checksum verification task failed: {error}"
                        ))
                        .with_source(error);
                        report_stop(progress, &error, downloaded, total_bytes);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        let final_destination = staged.destination().to_path_buf();
        if let Err(error) = staged.commit() {
            report_stop(progress, &error, downloaded, total_bytes);
            return Err(error);
        }

        let verified = verification.as_ref().is_some_and(|outcome| outcome.matched);
        progress.report(ProgressUpdate::completed(
            DOWNLOAD_OPERATION,
            downloaded,
            total_bytes,
        ));

        Ok(DownloadOutcome {
            destination: final_destination.to_string_lossy().into_owned(),
            bytes_downloaded: downloaded,
            total_bytes,
            verification,
            verified,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use super::{sanitized_url, validate_download_url, DownloadRequest, DownloadService};
    use crate::core::cancellation::CancellationToken;
    use crate::core::checksum::Sha256Checksum;
    use crate::core::error::ErrorCategory;
    use crate::core::filesystem::ManagedTempDir;
    use crate::core::progress::{ProgressPhase, ProgressReporter, ProgressUpdate};

    const HELLO_SHA256: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    struct TestServer {
        address: SocketAddr,
        handle: Option<thread::JoinHandle<()>>,
    }

    impl TestServer {
        fn start(handler: impl FnOnce(TcpStream) + Send + 'static) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
            let address = listener.local_addr().expect("server address");
            let handle = thread::spawn(move || {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                let mut request = Vec::new();
                let mut buffer = [0u8; 512];
                while request.len() < 8192 {
                    match stream.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(read) => {
                            request.extend_from_slice(&buffer[..read]);
                            if request.windows(4).any(|window| window == b"\r\n\r\n") {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                handler(stream);
            });

            Self {
                address,
                handle: Some(handle),
            }
        }

        fn url(&self, path: &str) -> String {
            format!("http://{}{}", self.address, path)
        }

        fn join(mut self) {
            if let Some(handle) = self.handle.take() {
                handle.join().expect("test server should finish");
            }
        }
    }

    impl Drop for TestServer {
        fn drop(&mut self) {
            let _ = self.handle.take();
        }
    }

    #[derive(Clone, Default)]
    struct Recorder {
        updates: Arc<Mutex<Vec<ProgressUpdate>>>,
    }

    impl Recorder {
        fn new() -> Self {
            Self::default()
        }

        fn updates(&self) -> Vec<ProgressUpdate> {
            self.updates.lock().expect("lock").clone()
        }
    }

    impl ProgressReporter for Recorder {
        fn report(&self, update: ProgressUpdate) {
            self.updates.lock().expect("lock").push(update);
        }
    }

    fn list_names(directory: &std::path::Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(directory)
            .expect("read dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    #[test]
    fn validates_supported_urls_and_rejects_bad_ones() {
        assert!(validate_download_url("https://example.invalid/file").is_ok());
        assert!(validate_download_url("http://127.0.0.1:8080/file").is_ok());
        assert!(validate_download_url("http://localhost/file").is_ok());

        for bad in [
            "",
            "not a url",
            "ftp://example.invalid/file",
            "file:///etc/passwd",
            "data:text/plain,hello",
            "https://user:pass@example.invalid/file",
            " https://example.invalid/file",
        ] {
            let error = validate_download_url(bad).expect_err("URL must be rejected");
            assert_eq!(error.category(), ErrorCategory::Validation, "url: {bad}");
        }

        let url = validate_download_url("https://example.invalid/file?token=secret#frag")
            .expect("URL should parse");
        assert_eq!(sanitized_url(&url), "https://example.invalid/file");
    }

    #[tokio::test]
    async fn downloads_stream_to_file_with_progress() {
        let server = TestServer::start(|mut stream| {
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nhello",
            );
            let _ = stream.flush();
            thread::sleep(Duration::from_millis(60));
            let _ = stream.write_all(b"world");
            let _ = stream.flush();
        });
        let temp = ManagedTempDir::create("download-progress").expect("temp dir");
        let destination = temp.path().join("artifact.bin");
        let recorder = Recorder::new();
        let service = DownloadService::new().expect("service");

        let outcome = service
            .download(
                &DownloadRequest::new(server.url("/file"), &destination),
                None,
                &recorder,
            )
            .await
            .expect("download should succeed");

        assert_eq!(std::fs::read(&destination).expect("read"), b"helloworld");
        assert_eq!(outcome.bytes_downloaded, 10);
        assert_eq!(outcome.total_bytes, Some(10));
        assert!(!outcome.verified);
        assert_eq!(outcome.verification, None);
        assert_eq!(list_names(temp.path()), vec!["artifact.bin".to_string()]);

        let updates = recorder.updates();
        assert_eq!(updates[0].phase, ProgressPhase::Started);
        assert_eq!(updates[0].total, Some(10));
        assert!(updates
            .iter()
            .any(|update| update.phase == ProgressPhase::Progress && update.completed < 10));
        assert_eq!(
            updates.last().expect("last update").phase,
            ProgressPhase::Completed
        );
        assert_eq!(updates.last().expect("last update").completed, 10);
        server.join();
    }

    #[tokio::test]
    async fn handles_unknown_content_length() {
        let server = TestServer::start(|mut stream| {
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nunknown-length-body");
            let _ = stream.flush();
        });
        let temp = ManagedTempDir::create("download-unknown").expect("temp dir");
        let destination = temp.path().join("body.bin");
        let recorder = Recorder::new();
        let service = DownloadService::new().expect("service");

        let outcome = service
            .download(
                &DownloadRequest::new(server.url("/file"), &destination),
                None,
                &recorder,
            )
            .await
            .expect("download should succeed");

        assert_eq!(
            std::fs::read(&destination).expect("read"),
            b"unknown-length-body"
        );
        assert_eq!(outcome.total_bytes, None);
        assert_eq!(outcome.bytes_downloaded, 19);
        assert_eq!(recorder.updates().last().expect("last update").total, None);
        server.join();
    }

    #[tokio::test]
    async fn verifies_expected_checksum_and_rejects_mismatch() {
        let server = TestServer::start(|mut stream| {
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
            );
        });
        let temp = ManagedTempDir::create("download-checksum").expect("temp dir");
        let service = DownloadService::new().expect("service");
        let recorder = Recorder::new();
        let expected = Sha256Checksum::parse(HELLO_SHA256).expect("checksum");

        let destination = temp.path().join("verified.txt");
        let outcome = service
            .download(
                &DownloadRequest::new(server.url("/first"), &destination)
                    .with_expected_sha256(expected.clone()),
                None,
                &recorder,
            )
            .await
            .expect("verified download should succeed");
        assert!(outcome.verified);
        assert!(outcome
            .verification
            .as_ref()
            .is_some_and(|verification| verification.matched));

        let wrong_server = TestServer::start(|mut stream| {
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
            );
        });
        let mismatch_destination = temp.path().join("mismatch.txt");
        let wrong = Sha256Checksum::parse(&"0".repeat(64)).expect("wrong checksum");
        let error = service
            .download(
                &DownloadRequest::new(wrong_server.url("/second"), &mismatch_destination)
                    .with_expected_sha256(wrong),
                None,
                &recorder,
            )
            .await
            .expect_err("mismatched checksum must fail");

        assert_eq!(error.category(), ErrorCategory::Integrity);
        assert_eq!(error.code(), "checksum_mismatch");
        assert!(!mismatch_destination.exists());
        assert_eq!(list_names(temp.path()), vec!["verified.txt".to_string()]);
        server.join();
        wrong_server.join();
    }

    #[tokio::test]
    async fn rejects_http_error_and_cleans_up() {
        let server = TestServer::start(|mut stream| {
            let _ = stream.write_all(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nnot found",
            );
        });
        let temp = ManagedTempDir::create("download-404").expect("temp dir");
        let destination = temp.path().join("missing.bin");
        let recorder = Recorder::new();
        let service = DownloadService::new().expect("service");

        let error = service
            .download(
                &DownloadRequest::new(server.url("/missing"), &destination),
                None,
                &recorder,
            )
            .await
            .expect_err("404 must fail");

        assert_eq!(error.category(), ErrorCategory::Network);
        assert_eq!(error.code(), "http_status_error");
        assert!(!destination.exists());
        assert!(list_names(temp.path()).is_empty());
        server.join();
    }

    #[tokio::test]
    async fn cleans_up_interrupted_download() {
        let server = TestServer::start(|mut stream| {
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nhello",
            );
            let _ = stream.flush();
            // Close the connection before the announced byte count is sent.
        });
        let temp = ManagedTempDir::create("download-interrupted").expect("temp dir");
        let destination = temp.path().join("partial.bin");
        let recorder = Recorder::new();
        let service = DownloadService::new().expect("service");

        let error = service
            .download(
                &DownloadRequest::new(server.url("/partial"), &destination),
                None,
                &recorder,
            )
            .await
            .expect_err("interrupted download must fail");

        assert_eq!(error.category(), ErrorCategory::Network);
        assert!(!destination.exists());
        assert!(list_names(temp.path()).is_empty());
        server.join();
    }

    #[tokio::test]
    async fn refuses_to_overwrite_existing_destination() {
        let temp = ManagedTempDir::create("download-overwrite").expect("temp dir");
        let destination = temp.path().join("existing.bin");
        std::fs::write(&destination, b"original").expect("write existing file");
        let service = DownloadService::new().expect("service");

        let error = service
            .download(
                &DownloadRequest::new("http://127.0.0.1:1/never", &destination),
                None,
                &Recorder::new(),
            )
            .await
            .expect_err("existing destination must not be overwritten");

        assert_eq!(error.category(), ErrorCategory::FileSystem);
        assert_eq!(error.code(), "destination_exists");
        assert_eq!(std::fs::read(&destination).expect("read"), b"original");
        assert_eq!(list_names(temp.path()), vec!["existing.bin".to_string()]);
    }

    #[tokio::test]
    async fn cancels_download_and_cleans_up() {
        let server = TestServer::start(|mut stream| {
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\nConnection: close\r\n\r\nhello",
            );
            let _ = stream.flush();
            thread::sleep(Duration::from_millis(500));
            let _ = stream.write_all(&vec![b'x'; 995]);
        });
        let temp = ManagedTempDir::create("download-cancel").expect("temp dir");
        let destination = temp.path().join("cancelled.bin");
        let service = DownloadService::new().expect("service");
        let token = CancellationToken::new();
        let cancelling_token = token.clone();
        let recorder = move |update: ProgressUpdate| {
            if update.phase == ProgressPhase::Progress {
                cancelling_token.cancel();
            }
        };

        let started = std::time::Instant::now();
        let error = service
            .download(
                &DownloadRequest::new(server.url("/large"), &destination),
                Some(&token),
                &recorder,
            )
            .await
            .expect_err("cancelled download must fail");

        assert_eq!(error.category(), ErrorCategory::Cancellation);
        assert_eq!(error.code(), "cancelled");
        assert!(started.elapsed() < Duration::from_millis(400));
        assert!(!destination.exists());
        assert!(list_names(temp.path()).is_empty());
    }

    #[tokio::test]
    async fn returns_cancellation_for_pre_cancelled_token() {
        let temp = ManagedTempDir::create("download-pre-cancel").expect("temp dir");
        let destination = temp.path().join("never.bin");
        let service = DownloadService::new().expect("service");
        let token = CancellationToken::new();
        token.cancel();

        let error = service
            .download(
                &DownloadRequest::new("https://example.invalid/file", &destination),
                Some(&token),
                &Recorder::new(),
            )
            .await
            .expect_err("pre-cancelled download must fail");

        assert_eq!(error.category(), ErrorCategory::Cancellation);
        assert!(!destination.exists());
        assert!(list_names(temp.path()).is_empty());
    }

    #[tokio::test]
    async fn errors_do_not_expose_query_tokens_or_urls() {
        let server = TestServer::start(|mut stream| {
            let _ = stream.write_all(
                b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 4\r\nConnection: close\r\n\r\nfail",
            );
        });
        let temp = ManagedTempDir::create("download-secret").expect("temp dir");
        let destination = temp.path().join("secret.bin");
        let url = format!("{}?token=super-secret-token", server.url("/file"));
        let service = DownloadService::new().expect("service");

        let error = service
            .download(
                &DownloadRequest::new(url, &destination),
                None,
                &Recorder::new(),
            )
            .await
            .expect_err("server error must fail");
        let serialized = serde_json::to_string(&error).expect("serialize error");

        assert!(!serialized.contains("super-secret-token"));
        assert!(!serialized.contains("token="));
        assert!(!error.message().contains("127.0.0.1"));
        server.join();

        let connection_error = service
            .download(
                &DownloadRequest::new(
                    "http://127.0.0.1:1/file?token=super-secret-token",
                    &destination,
                ),
                None,
                &Recorder::new(),
            )
            .await
            .expect_err("connection failure should fail");
        let serialized =
            serde_json::to_string(&connection_error).expect("serialize connection error");
        assert!(!serialized.contains("super-secret-token"));
        assert!(!serialized.contains("127.0.0.1"));
    }

    #[tokio::test]
    async fn enforces_request_timeout_and_cleans_up() {
        let server = TestServer::start(|mut stream| {
            thread::sleep(Duration::from_millis(400));
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        });
        let temp = ManagedTempDir::create("download-timeout").expect("temp dir");
        let destination = temp.path().join("timed-out.bin");
        let service = DownloadService::new().expect("service");

        let error = service
            .download(
                &DownloadRequest::new(server.url("/slow"), &destination)
                    .with_timeout(Duration::from_millis(80)),
                None,
                &Recorder::new(),
            )
            .await
            .expect_err("slow server must time out");

        assert_eq!(error.category(), ErrorCategory::Network);
        assert!(!destination.exists());
        assert!(list_names(temp.path()).is_empty());
    }

    #[tokio::test]
    async fn rejects_invalid_urls_before_touching_destination() {
        let temp = ManagedTempDir::create("download-invalid").expect("temp dir");
        let destination = temp.path().join("file.bin");
        let service = DownloadService::new().expect("service");

        for url in [
            "ftp://example.invalid/file",
            "file:///etc/passwd",
            "not a url",
        ] {
            let error = service
                .download(
                    &DownloadRequest::new(url, &destination),
                    None,
                    &Recorder::new(),
                )
                .await
                .expect_err("invalid url must fail");
            assert_eq!(error.category(), ErrorCategory::Validation);
            assert!(!destination.exists());
            assert!(list_names(temp.path()).is_empty());
        }
    }
}
