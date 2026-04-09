use std::fmt;
use colored::*;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub enum LogLevel {
    Error,
    Fatal,
    Warning,
}

#[derive(Debug, Serialize)]
pub struct LogEntry {
    pub line_number: usize,
    pub level: LogLevel,
    pub message: String,
    pub context: Vec<String>,
    pub count: usize,
    pub suggested_fix: Option<String>,
}

impl fmt::Display for LogEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let level_str = match self.level {
            LogLevel::Error => "ERROR".red().bold(),
            LogLevel::Fatal => "FATAL".red().bold().on_black(),
            LogLevel::Warning => "WARN".yellow(),
        };

        let mut output = format!(
            "[Line {}] {}: {} (Seen {} times)",
            self.line_number, level_str, self.message, self.count
        );

        if !self.context.is_empty() {
            output.push_str("\n   Context:");
            for ctx_line in &self.context {
                output.push_str(&format!("\n     | {}", ctx_line.dimmed()));
            }
        }

        if let Some(fix) = &self.suggested_fix {
            output.push_str(&format!("\n   💡 Suggestion: {}", fix.green().italic()));
        }

        write!(f, "{}", output)
    }
}