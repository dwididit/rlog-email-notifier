use regex::Regex;
use crate::model::LogEvent;

pub struct LogParser {
    log_pattern: Regex,
    stacktrace_pattern: Regex,
    current_event: Option<LogEvent>,
    in_stacktrace: bool,
}

impl LogParser {
    pub fn new() -> Self {
        let log_pattern = Regex::new(
            r"^(\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2})\s+(ERROR|WARN|INFO|DEBUG|TRACE)\s+(.+?)\s+-\s+(.+)$"
        ).unwrap();

        let stacktrace_pattern = Regex::new(
            r"^\s*(at\s+|Caused by:|Exception|Error|\.\.\.\s*\d+\s+more)"
        ).unwrap();

        Self {
            log_pattern,
            stacktrace_pattern,
            current_event: None,
            in_stacktrace: false,
        }
    }

    pub fn parse_line(&mut self, line: &str) -> Option<LogEvent> {
        let trimmed = line.trim_end();

        if self.is_new_error(trimmed) {
            let completed_event = self.current_event.take();
            self.current_event = self.parse_log_line(trimmed);
            self.in_stacktrace = false;
            return completed_event;
        }

        if self.is_stacktrace_line(trimmed) {
            self.append_stacktrace(trimmed);
            self.in_stacktrace = true;
            return None;
        }

        if trimmed.is_empty() && self.in_stacktrace {
            let completed_event = self.current_event.take();
            self.in_stacktrace = false;
            return completed_event;
        }

        if self.in_stacktrace {
            self.append_stacktrace(trimmed);
        }

        None
    }

    #[allow(dead_code)]
    pub fn finish(&mut self) -> Option<LogEvent> {
        self.current_event.take()
    }

    fn is_new_error(&self, line: &str) -> bool {
        if let Some(caps) = self.log_pattern.captures(line) {
            let level = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            return level == "ERROR" || level == "WARN";
        }
        false
    }

    fn parse_log_line(&self, line: &str) -> Option<LogEvent> {
        if let Some(caps) = self.log_pattern.captures(line) {
            let timestamp = caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            let level = caps.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
            let logger = caps.get(3).map(|m| m.as_str().to_string()).unwrap_or_default();
            let message = caps.get(4).map(|m| m.as_str().to_string()).unwrap_or_default();

            Some(LogEvent::new(timestamp, level, logger, message))
        } else {
            None
        }
    }

    fn is_stacktrace_line(&self, line: &str) -> bool {
        if line.is_empty() {
            return false;
        }

        if self.stacktrace_pattern.is_match(line) {
            return true;
        }

        if line.starts_with("java.") || line.starts_with("javax.")
            || line.starts_with("org.") || line.starts_with("com.") {
            return true;
        }

        false
    }

    fn append_stacktrace(&mut self, line: &str) {
        if let Some(ref mut event) = self.current_event {
            event.add_stacktrace_line(line.to_string());

            if line.contains("Caused by:") {
                let parts: Vec<&str> = line.splitn(2, "Caused by:").collect();
                if parts.len() > 1 {
                    event.set_root_cause(parts[1].trim().to_string());
                }
            }
        }
    }
}

impl Default for LogParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error_line() {
        let mut parser = LogParser::new();
        let line = "2025-10-18 12:40:17 ERROR com.example.OrderService - Failed to process order";
        let event = parser.parse_line(line);
        assert!(event.is_none());

        let current = parser.current_event.as_ref().unwrap();
        assert_eq!(current.level, "ERROR");
        assert_eq!(current.logger, "com.example.OrderService");
        assert_eq!(current.message, "Failed to process order");
    }

    #[test]
    fn test_parse_stacktrace() {
        let mut parser = LogParser::new();
        parser.parse_line("2025-10-18 12:40:17 ERROR com.example.Service - Error occurred");
        parser.parse_line("java.lang.NullPointerException");
        parser.parse_line("   at com.example.Service.method(Service.java:42)");

        let event = parser.finish().unwrap();
        assert_eq!(event.stacktrace.len(), 2);
        assert!(event.stacktrace[0].contains("NullPointerException"));
    }
}
