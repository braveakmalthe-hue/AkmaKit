//! Reusable backend infrastructure for AkmaKit.
//!
//! This module provides typed errors, cancellation, progress reporting, controlled
//! process execution, safe filesystem helpers, streaming downloads, SHA-256
//! verification, and validated toolchain manifests. It does not install software.

pub mod cancellation;
pub mod checksum;
pub mod download;
pub mod error;
pub mod filesystem;
pub mod manifest;
pub mod process;
pub mod progress;

pub use cancellation::CancellationToken;
pub use error::{AppError, AppResult, ErrorCategory};
pub use progress::{ProgressPhase, ProgressReporter, ProgressUpdate};
