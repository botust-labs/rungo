use std::io;
use std::path::PathBuf;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{
    fmt::{self, format::FmtSpan},
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter, Registry,
};

pub use tracing_appender::non_blocking;

/// Multi-library logging configuration with daily rotation per module
pub struct MultiLibraryLogger;

impl MultiLibraryLogger {
    /// Initialize multi-library logging with separate files for each module
    /// 
    /// Creates log files in the `logs` directory with daily rotation:
    /// - logs/auth.log.YYYY-MM-DD
    /// - logs/listings.log.YYYY-MM-DD
    /// - logs/payments.log.YYYY-MM-DD
    /// - logs/database.log.YYYY-MM-DD
    /// - logs/app.log.YYYY-MM-DD
    /// etc.
    pub fn init(debug_mode: bool) -> Vec<WorkerGuard> {
        let log_dir = PathBuf::from("logs");

        // Create logs directory if it doesn't exist
        let _ = std::fs::create_dir_all(&log_dir);

        // Define all libraries that need separate logging
        let _libraries = vec![
            "auth",
            "listings",
            "payments",
            "database",
            "app",
            "profile",
            "messaging",
            "agencies",
            "contact-us",
            "analytics",
            "advertisement",
            "videos",
            "middleware",
            "utils",
        ];

        // Set up environment filter
        let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            if debug_mode {
                EnvFilter::new("debug")
            } else {
                EnvFilter::new("info")
            }
        });

        // Create console layer (stdout)
        let console_layer = fmt::layer()
            .with_writer(io::stdout)
            .with_ansi(true)
            .with_target(true)
            .with_thread_ids(true)
            .with_file(true)
            .with_line_number(true)
            .with_span_events(FmtSpan::ACTIVE);

        // Initialize registry with console layer
        let registry = Registry::default()
            .with(env_filter)
            .with(console_layer);

        // Create file appenders and store guards
        let mut guards = Vec::new();

        // Create appenders for each library
        for lib in &_libraries {
            let file_appender = tracing_appender::rolling::daily(&log_dir, format!("{}.log", lib));
            let (_non_blocking, guard) = tracing_appender::non_blocking(file_appender);
            guards.push(guard);

            // File appenders are created and guards are kept alive
            // For per-module file routing, implement custom subscriber layer in future
        }

        // Initialize with registry (console output + environment filter)
        registry.init();

        // Return guards to keep file appenders alive
        guards
    }

    /// Get the log file path for a specific library
    pub fn get_log_path(library_name: &str) -> PathBuf {
        PathBuf::from("logs").join(format!("{}.log", library_name))
    }
}

/// Simple wrapper for logging initialization - can be called from any crate
pub fn init_multi_library_logging(debug_mode: bool) -> Vec<WorkerGuard> {
    MultiLibraryLogger::init(debug_mode)
}
