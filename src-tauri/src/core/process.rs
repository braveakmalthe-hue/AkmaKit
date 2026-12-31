use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::Command;

use crate::core::cancellation::CancellationToken;
use crate::core::error::{AppError, AppResult};

/// A controlled executable and argument list. Commands are never passed through a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    program: PathBuf,
    args: Vec<OsString>,
    timeout: Option<Duration>,
}

impl CommandSpec {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            timeout: None,
        }
    }

    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    /// Set a total execution timeout. No timeout is applied when this is not called.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    pub fn arguments(&self) -> &[OsString] {
        &self.args
    }

    pub fn timeout_duration(&self) -> Option<Duration> {
        self.timeout
    }
}

/// Captured output of a completed process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl ProcessOutput {
    /// True only when the process exited normally with status code 0.
    pub fn success(&self) -> bool {
        self.exit_code == Some(0)
    }
}

fn cancelled_error() -> AppError {
    AppError::cancellation("Process execution was cancelled.")
}

fn map_spawn_error(program: &Path, error: std::io::Error) -> AppError {
    let name = program.display();
    match error.kind() {
        std::io::ErrorKind::NotFound => {
            AppError::process("process_not_found", format!("Executable not found: {name}"))
                .with_source(error)
        }
        std::io::ErrorKind::PermissionDenied => AppError::permission(
            "process_permission_denied",
            format!("Permission denied when starting executable: {name}"),
        )
        .with_source(error),
        _ => AppError::process(
            "process_spawn_failed",
            format!("Could not start executable {name}: {error}"),
        )
        .with_source(error),
    }
}

enum StopReason {
    Cancelled,
    TimedOut,
}

/// Run a controlled process, capture stdout and stderr, and enforce timeout and cancellation.
///
/// The executable is started directly with an argument array. No shell is invoked.
pub async fn execute(
    spec: &CommandSpec,
    cancellation: Option<&CancellationToken>,
) -> AppResult<ProcessOutput> {
    if spec.program.as_os_str().is_empty() {
        return Err(AppError::validation(
            "invalid_process",
            "Process executable path must not be empty.",
        ));
    }
    if cancellation.is_some_and(CancellationToken::is_cancelled) {
        return Err(cancelled_error());
    }

    let mut command = Command::new(&spec.program);
    command
        .args(&spec.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let mut child = command
        .spawn()
        .map_err(|error| map_spawn_error(&spec.program, error))?;

    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::internal("Process stdout pipe was not available after spawn."))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::internal("Process stderr pipe was not available after spawn."))?;

    let stdout_task = tokio::spawn(async move {
        let mut buffer = Vec::new();
        stdout.read_to_end(&mut buffer).await.map(|_| buffer)
    });
    let stderr_task = tokio::spawn(async move {
        let mut buffer = Vec::new();
        stderr.read_to_end(&mut buffer).await.map(|_| buffer)
    });

    let (status_result, stop_reason) = {
        let wait = child.wait();
        tokio::pin!(wait);

        tokio::select! {
            biased;
            result = &mut wait => (Some(result), None),
            _ = async {
                match cancellation {
                    Some(token) => token.cancelled().await,
                    None => std::future::pending::<()>().await,
                }
            } => (None, Some(StopReason::Cancelled)),
            _ = async {
                match spec.timeout {
                    Some(duration) => tokio::time::sleep(duration).await,
                    None => std::future::pending::<()>().await,
                }
            } => (None, Some(StopReason::TimedOut)),
        }
    };

    if let Some(reason) = stop_reason {
        let _ = child.kill().await;
        let _ = child.wait().await;
        stdout_task.abort();
        stderr_task.abort();
        return Err(match reason {
            StopReason::Cancelled => cancelled_error(),
            StopReason::TimedOut => AppError::process(
                "process_timeout",
                format!("Process timed out: {}", spec.program.display()),
            ),
        });
    }

    let status = status_result
        .ok_or_else(|| AppError::internal("Process wait completed without a status."))?
        .map_err(|error| {
            AppError::process(
                "process_wait_failed",
                format!("Failed to wait for process: {error}"),
            )
            .with_source(error)
        })?;

    let stdout_buffer = stdout_task
        .await
        .map_err(|error| {
            AppError::process(
                "process_output_failed",
                format!("Failed to collect process stdout: {error}"),
            )
        })?
        .map_err(|error| {
            AppError::process(
                "process_output_failed",
                format!("Failed to read process stdout: {error}"),
            )
            .with_source(error)
        })?;
    let stderr_buffer = stderr_task
        .await
        .map_err(|error| {
            AppError::process(
                "process_output_failed",
                format!("Failed to collect process stderr: {error}"),
            )
        })?
        .map_err(|error| {
            AppError::process(
                "process_output_failed",
                format!("Failed to read process stderr: {error}"),
            )
            .with_source(error)
        })?;

    Ok(ProcessOutput {
        exit_code: status.code(),
        stdout: String::from_utf8_lossy(&stdout_buffer).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_buffer).into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{execute, CommandSpec};
    use crate::core::cancellation::CancellationToken;
    use crate::core::error::ErrorCategory;

    #[cfg(unix)]
    fn success_spec() -> CommandSpec {
        CommandSpec::new("/bin/echo").args(["hello", "a;b"])
    }

    #[cfg(windows)]
    fn success_spec() -> CommandSpec {
        CommandSpec::new("cmd").args(["/C", "echo", "hello"])
    }

    #[cfg(unix)]
    fn failure_spec() -> CommandSpec {
        CommandSpec::new("/bin/sh").args(["-c", "echo problem >&2; exit 3"])
    }

    #[cfg(windows)]
    fn failure_spec() -> CommandSpec {
        CommandSpec::new("cmd").args(["/C", "echo problem 1>&2 & exit 3"])
    }

    #[cfg(unix)]
    fn slow_spec() -> CommandSpec {
        CommandSpec::new("sleep").args(["5"])
    }

    #[cfg(windows)]
    fn slow_spec() -> CommandSpec {
        CommandSpec::new("ping").args(["-n", "10", "127.0.0.1"])
    }

    #[test]
    fn builds_argument_array_without_a_shell() {
        let spec = CommandSpec::new("/bin/echo")
            .arg("hello world")
            .args(["--flag", "value"]);
        assert_eq!(spec.program(), std::path::Path::new("/bin/echo"));
        assert_eq!(spec.arguments().len(), 3);
        assert_eq!(spec.arguments()[0], "hello world");
        assert_eq!(spec.timeout_duration(), None);
    }

    #[tokio::test]
    async fn captures_stdout_and_success_status() {
        let output = execute(&success_spec(), None)
            .await
            .expect("process should run");

        assert!(output.success());
        assert_eq!(output.exit_code, Some(0));
        assert!(output.stdout.contains("hello"));
        #[cfg(unix)]
        assert!(output.stdout.contains("a;b"));
        assert!(output.stderr.is_empty());
    }

    #[tokio::test]
    async fn captures_non_zero_exit_status_and_stderr() {
        let output = execute(&failure_spec(), None)
            .await
            .expect("non-zero exit is captured, not an execution error");

        assert!(!output.success());
        assert_eq!(output.exit_code, Some(3));
        assert!(output.stderr.contains("problem"));
    }

    #[tokio::test]
    async fn reports_missing_executable() {
        let missing = std::env::temp_dir().join(format!(
            "akmakit-definitely-missing-executable-{}",
            std::process::id()
        ));
        let spec = CommandSpec::new(missing);

        let error = execute(&spec, None)
            .await
            .expect_err("missing executable should fail");

        assert_eq!(error.category(), ErrorCategory::Process);
        assert_eq!(error.code(), "process_not_found");
    }

    #[test]
    fn rejects_empty_program_path() {
        let error = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime")
            .block_on(execute(&CommandSpec::new(""), None))
            .expect_err("empty program should fail");
        assert_eq!(error.category(), ErrorCategory::Validation);
        assert_eq!(error.code(), "invalid_process");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn reports_permission_denied() {
        use std::os::unix::fs::PermissionsExt;

        let path = std::env::temp_dir().join(format!(
            "akmakit-no-exec-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("time")
                .as_nanos()
        ));
        std::fs::write(&path, "#!/bin/sh\nexit 0\n").expect("write fixture");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .expect("set permissions");

        let result = execute(&CommandSpec::new(&path), None).await;
        let _ = std::fs::remove_file(&path);

        let error = result.expect_err("non-executable file should fail");
        assert_eq!(error.category(), ErrorCategory::Permission);
        assert_eq!(error.code(), "process_permission_denied");
    }

    #[tokio::test]
    async fn enforces_timeout() {
        let spec = slow_spec().timeout(Duration::from_millis(100));
        let started = Instant::now();

        let error = execute(&spec, None)
            .await
            .expect_err("slow process should time out");

        assert_eq!(error.category(), ErrorCategory::Process);
        assert_eq!(error.code(), "process_timeout");
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[tokio::test]
    async fn supports_cancellation() {
        let token = CancellationToken::new();
        let canceller = token.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(80)).await;
            canceller.cancel();
        });
        let started = Instant::now();

        let error = execute(&slow_spec(), Some(&token))
            .await
            .expect_err("cancelled process should fail");

        assert_eq!(error.category(), ErrorCategory::Cancellation);
        assert_eq!(error.code(), "cancelled");
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[tokio::test]
    async fn returns_cancellation_for_an_already_cancelled_token() {
        let token = CancellationToken::new();
        token.cancel();

        let error = execute(&success_spec(), Some(&token))
            .await
            .expect_err("pre-cancelled token should prevent execution");

        assert_eq!(error.category(), ErrorCategory::Cancellation);
    }
}
