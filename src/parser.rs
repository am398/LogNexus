use crate::models::{LogEntry, LogLevel};
use regex::Regex;
use std::sync::OnceLock;

// Compiling regex is expensive. We do it exactly once and reuse it globally.
static ERROR_REGEX: OnceLock<Regex> = OnceLock::new();

pub fn parse_line(line_number: usize, line: &str) -> Option<LogEntry> {
    let regex = ERROR_REGEX.get_or_init(|| {
        // Matches standard build system errors, including Yocto task failures
        // Now handles [Warning], ASSERT, and log levels followed by colon or space
        Regex::new(r"(?i)\[?(error|fatal|failed|assert|warning)\]?[:\s]+(.*)$").unwrap()
    });

    if let Some(captures) = regex.captures(line) {
        let level_str = captures.get(1)?.as_str().to_lowercase();
        let message = captures.get(2)?.as_str().to_string();

        let level = match level_str.as_str() {
            "fatal" => LogLevel::Fatal,
            "error" | "failed" | "assert" => LogLevel::Error,
            "warning" => LogLevel::Warning,
            _ => return None,
        };

        return Some(LogEntry {
            line_number,
            level,
            message,
            context: Vec::new(),
            count: 1,
            suggested_fix: None,
        });
    }
    None
}