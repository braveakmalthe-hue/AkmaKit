use serde::{Deserialize, Serialize};

/// Lifecycle phase of a reported operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProgressPhase {
    Started,
    Progress,
    Completed,
    Cancelled,
    Failed,
}

/// Structured progress event from a backend operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressUpdate {
    pub operation: String,
    pub phase: ProgressPhase,
    pub completed: u64,
    pub total: Option<u64>,
}

impl ProgressUpdate {
    pub fn started(operation: impl Into<String>, total: Option<u64>) -> Self {
        Self {
            operation: operation.into(),
            phase: ProgressPhase::Started,
            completed: 0,
            total,
        }
    }

    pub fn progress(operation: impl Into<String>, completed: u64, total: Option<u64>) -> Self {
        Self {
            operation: operation.into(),
            phase: ProgressPhase::Progress,
            completed,
            total,
        }
    }

    pub fn completed(operation: impl Into<String>, completed: u64, total: Option<u64>) -> Self {
        Self {
            operation: operation.into(),
            phase: ProgressPhase::Completed,
            completed,
            total,
        }
    }

    pub fn cancelled(operation: impl Into<String>, completed: u64, total: Option<u64>) -> Self {
        Self {
            operation: operation.into(),
            phase: ProgressPhase::Cancelled,
            completed,
            total,
        }
    }

    pub fn failed(operation: impl Into<String>, completed: u64, total: Option<u64>) -> Self {
        Self {
            operation: operation.into(),
            phase: ProgressPhase::Failed,
            completed,
            total,
        }
    }

    /// Percentage in the range 0 to 100 when the total size is known and non-zero.
    pub fn percent(&self) -> Option<f64> {
        let total = self.total?;
        if total == 0 {
            return None;
        }
        let percent = (self.completed as f64 / total as f64) * 100.0;
        Some(percent.clamp(0.0, 100.0))
    }
}

/// Receives progress updates from backend operations.
pub trait ProgressReporter: Send + Sync {
    fn report(&self, update: ProgressUpdate);
}

/// Progress receiver for operations that do not need progress output.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopProgressReporter;

impl ProgressReporter for NoopProgressReporter {
    fn report(&self, _update: ProgressUpdate) {}
}

impl<F> ProgressReporter for F
where
    F: Fn(ProgressUpdate) + Send + Sync,
{
    fn report(&self, update: ProgressUpdate) {
        self(update);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::{NoopProgressReporter, ProgressPhase, ProgressReporter, ProgressUpdate};

    #[test]
    fn computes_percent_when_total_is_known() {
        let update = ProgressUpdate::progress("download", 25, Some(100));
        assert_eq!(update.percent(), Some(25.0));

        let unknown = ProgressUpdate::progress("download", 25, None);
        assert_eq!(unknown.percent(), None);

        let zero = ProgressUpdate::progress("download", 25, Some(0));
        assert_eq!(zero.percent(), None);

        let over = ProgressUpdate::progress("download", 120, Some(100));
        assert_eq!(over.percent(), Some(100.0));
    }

    #[test]
    fn closure_reporter_receives_updates() {
        let updates = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&updates);
        let reporter = move |update: ProgressUpdate| {
            sink.lock().expect("lock").push(update);
        };

        reporter.report(ProgressUpdate::started("download", Some(10)));
        reporter.report(ProgressUpdate::completed("download", 10, Some(10)));

        let recorded = updates.lock().expect("lock");
        assert_eq!(recorded.len(), 2);
        assert_eq!(recorded[0].phase, ProgressPhase::Started);
        assert_eq!(recorded[1].phase, ProgressPhase::Completed);
        assert_eq!(recorded[1].completed, 10);
    }

    #[test]
    fn noop_reporter_accepts_updates() {
        NoopProgressReporter.report(ProgressUpdate::failed("download", 1, None));
    }
}
