// Copyright (c) 2024 Mudit Bhargava
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//

// logger.rs
//
// This file contains the logging infrastructure for the MIPS simulator.
// It provides two logging mechanisms:
//   1. Integration with the `log` crate via `env_logger` for global logging
//      (used via `log::info!()`, `log::debug!()`, etc. throughout the codebase).
//   2. A `Logger` struct for explicit file-based logging (legacy API).
//
// Usage:
//   Call `init_logging()` at startup to configure the global logger.
//   Pass `--log` on the CLI to enable file logging; without it, only console
//   output at warn+ level is produced.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::Mutex;

/// Log level for the custom Logger (maps to `log` crate levels).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug = 0,
    Info = 1,
    Warning = 2,
    Error = 3,
}

impl LogLevel {
    /// Convert to `log::LevelFilter` for env_logger integration.
    pub fn to_level_filter(self) -> log::LevelFilter {
        match self {
            LogLevel::Debug => log::LevelFilter::Debug,
            LogLevel::Info => log::LevelFilter::Info,
            LogLevel::Warning => log::LevelFilter::Warn,
            LogLevel::Error => log::LevelFilter::Error,
        }
    }
}

// Global file handle for the log file writer.
// When set, `env_logger` will also write to this file.
static LOG_FILE: Mutex<Option<File>> = Mutex::new(None);

/// Initialize the global logging system.
///
/// - `log_file_path`: If `Some`, log messages are also written to this file.
/// - `level`: Minimum log level to record.
///
/// This should be called once at the start of `main()`. After this call,
/// all `log::info!()`, `log::debug!()`, etc. macros work globally.
pub fn init_logging(log_file_path: Option<&str>, level: LogLevel) {
    // If a log file is requested, open it and store the handle.
    if let Some(path) = log_file_path {
        match OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
        {
            Ok(file) => {
                if let Ok(mut guard) = LOG_FILE.lock() {
                    *guard = Some(file);
                }
            },
            Err(e) => {
                eprintln!("Warning: could not open log file '{}': {}", path, e);
            },
        }
    }

    let level_filter = level.to_level_filter();

    env_logger::Builder::new()
        .filter_level(level_filter)
        .format(move |buf, record| {
            let timestamp = buf.timestamp_seconds();
            let line = format!(
                "[{} {:5} {}] {}\n",
                timestamp,
                record.level(),
                record.module_path().unwrap_or(""),
                record.args()
            );

            // Write to stderr (default env_logger behavior)
            buf.write_all(line.as_bytes())?;

            // Also write to the log file if one is configured.
            if let Ok(mut guard) = LOG_FILE.lock() {
                if let Some(ref mut file) = *guard {
                    let _: Result<(), std::io::Error> = file.write_all(line.as_bytes());
                    let _: Result<(), std::io::Error> = file.flush();
                }
            }

            Ok(())
        })
        .init();
}

/// Legacy `Logger` struct for explicit file-based logging.
///
/// Prefer using `log::info!()` / `log::debug!()` / etc. macros instead.
/// This struct is retained for backward compatibility and for cases where
/// a dedicated log file separate from the global logger is needed.
pub struct Logger {
    pub file: Option<File>,
    pub level: LogLevel,
}

impl Logger {
    pub fn new(file_path: Option<&str>, level: LogLevel) -> Self {
        let file = file_path.and_then(|path| {
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(path)
                .ok()
        });
        Self { file, level }
    }

    pub fn log(&mut self, level: LogLevel, message: &str) {
        if level >= self.level {
            let log_message = format!("[{:?}] {}\n", level, message);
            if let Some(file) = &mut self.file {
                let _ = file.write_all(log_message.as_bytes());
                let _ = file.flush();
            } else {
                print!("{}", log_message);
            }
        }
    }

    pub fn debug(&mut self, message: &str) {
        self.log(LogLevel::Debug, message);
    }

    pub fn info(&mut self, message: &str) {
        self.log(LogLevel::Info, message);
    }

    pub fn warning(&mut self, message: &str) {
        self.log(LogLevel::Warning, message);
    }

    pub fn error(&mut self, message: &str) {
        self.log(LogLevel::Error, message);
    }
}
