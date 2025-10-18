use sha2::{Sha256, Digest};
use colored::*;

#[allow(dead_code)]
pub fn hash_stacktrace(stacktrace: &[String]) -> String {
    let mut hasher = Sha256::new();
    for line in stacktrace {
        hasher.update(line.as_bytes());
    }
    let result = hasher.finalize();
    format!("{:x}", result)
}

#[allow(dead_code)]
pub fn parse_timestamp(line: &str) -> Option<String> {
    // Simple extraction of timestamp at the beginning of the line
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() >= 2 {
        // Check if first two parts look like a date and time
        if parts[0].contains('-') && parts[1].contains(':') {
            return Some(format!("{} {}", parts[0], parts[1]));
        }
    }
    None
}

pub fn colorize_level(level: &str) -> ColoredString {
    match level.to_uppercase().as_str() {
        "ERROR" => level.red().bold(),
        "WARN" | "WARNING" => level.yellow().bold(),
        "INFO" => level.green(),
        "DEBUG" => level.blue(),
        "TRACE" => level.purple(),
        _ => level.normal(),
    }
}

pub fn format_log_event(event: &crate::model::LogEvent) -> String {
    let mut output = String::new();
    output.push_str(&format!("{} ", colorize_level(&event.level)));
    output.push_str(&format!("[{}] ", event.timestamp));
    output.push_str(&format!("{}: {}\n", event.logger.cyan(), event.message));

    if let Some(root_cause) = &event.root_cause {
        output.push_str(&format!("  Root Cause: {}\n", root_cause.red()));
    }

    if !event.stacktrace.is_empty() {
        output.push_str(&format!("  Stacktrace ({} lines)\n", event.stacktrace.len()));
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_stacktrace() {
        let stacktrace = vec![
            "java.lang.NullPointerException".to_string(),
            "at com.example.Service.method(Service.java:42)".to_string(),
        ];
        let hash = hash_stacktrace(&stacktrace);
        assert_eq!(hash.len(), 64); // SHA256 produces 64 hex characters
    }

    #[test]
    fn test_parse_timestamp() {
        let line = "2025-10-18 12:40:17 ERROR com.example.Service - Error message";
        let timestamp = parse_timestamp(line);
        assert_eq!(timestamp, Some("2025-10-18 12:40:17".to_string()));
    }

    #[test]
    fn test_parse_timestamp_invalid() {
        let line = "Invalid log line";
        let timestamp = parse_timestamp(line);
        assert_eq!(timestamp, None);
    }
}
