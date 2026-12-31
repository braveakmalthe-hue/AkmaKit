use std::io;
use std::path::Path;
use std::process::Command;

/// Captured output of a read-only inspection command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Runs a controlled executable with a fixed argument list.
pub trait CommandRunner: Send + Sync {
    fn run(&self, program: &Path, args: &[&str]) -> io::Result<CommandOutput>;
}

/// The real process runner. Detection only calls version commands such as
/// `java -version` and never uses a shell.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemCommandRunner;

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &Path, args: &[&str]) -> io::Result<CommandOutput> {
        let output = Command::new(program).args(args).output()?;

        Ok(CommandOutput {
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

#[cfg(test)]
pub use mock::MockProcess;

#[cfg(test)]
mod mock {
    use std::collections::BTreeMap;
    use std::io;
    use std::path::Path;

    use super::{CommandOutput, CommandRunner};

    /// In-memory command responses for deterministic detection tests.
    #[derive(Debug, Default, Clone)]
    pub struct MockProcess {
        responses: BTreeMap<String, Result<CommandOutput, io::ErrorKind>>,
    }

    impl MockProcess {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn with_response(
            mut self,
            program: &str,
            stdout: &str,
            stderr: &str,
            exit_code: Option<i32>,
        ) -> Self {
            self.responses.insert(
                program.to_string(),
                Ok(CommandOutput {
                    exit_code,
                    stdout: stdout.to_string(),
                    stderr: stderr.to_string(),
                }),
            );
            self
        }

        pub fn with_error(mut self, program: &str, kind: io::ErrorKind) -> Self {
            self.responses.insert(program.to_string(), Err(kind));
            self
        }

        fn lookup(&self, program: &Path) -> Result<CommandOutput, io::Error> {
            let key = program.to_string_lossy();
            let by_path = self.responses.get(key.as_ref());
            let by_file_name = program
                .file_name()
                .and_then(|name| self.responses.get(name.to_string_lossy().as_ref()));
            match by_path.or(by_file_name) {
                Some(Ok(output)) => Ok(output.clone()),
                Some(Err(kind)) => Err(io::Error::new(*kind, "injected process error")),
                None => Err(io::Error::new(io::ErrorKind::NotFound, "program not found")),
            }
        }
    }

    impl CommandRunner for MockProcess {
        fn run(&self, program: &Path, _args: &[&str]) -> io::Result<CommandOutput> {
            self.lookup(program)
        }
    }
}
