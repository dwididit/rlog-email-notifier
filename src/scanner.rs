use std::path::{Path, PathBuf};
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};
use anyhow::{Context, Result};
use crate::model::LogEvent;
use crate::parser::LogParser;
use glob::glob;

pub struct LogScanner {
    files: Vec<PathBuf>,
}

impl LogScanner {
    pub fn new(pattern: &str) -> Result<Self> {
        let files = if pattern.contains('*') || pattern.contains('?') {
            // Glob pattern
            let mut matched_files = Vec::new();
            for entry in glob(pattern).context("Failed to parse glob pattern")? {
                match entry {
                    Ok(path) => {
                        if path.is_file() {
                            matched_files.push(path);
                        }
                    }
                    Err(e) => eprintln!("Error reading glob entry: {}", e),
                }
            }
            matched_files
        } else {
            // Single file or directory
            let path = Path::new(pattern);
            if path.is_dir() {
                // Scan all .log files in directory
                let mut dir_files = Vec::new();
                let pattern_str = format!("{}/*.log", pattern.trim_end_matches('/'));
                for entry in glob(&pattern_str).context("Failed to scan directory")? {
                    match entry {
                        Ok(p) => {
                            if p.is_file() {
                                dir_files.push(p);
                            }
                        }
                        Err(e) => eprintln!("Error reading directory entry: {}", e),
                    }
                }
                dir_files
            } else {
                vec![path.to_path_buf()]
            }
        };

        if files.is_empty() {
            anyhow::bail!("No log files found matching pattern: {}", pattern);
        }

        Ok(Self { files })
    }

    pub async fn scan(&self) -> Result<Vec<(String, Vec<LogEvent>)>> {
        let mut results = Vec::new();

        for file_path in &self.files {
            println!("Scanning: {}", file_path.display());

            let events = self.scan_file(file_path).await?;

            if !events.is_empty() {
                results.push((
                    file_path.to_string_lossy().to_string(),
                    events,
                ));
            }
        }

        Ok(results)
    }

    async fn scan_file(&self, path: &Path) -> Result<Vec<LogEvent>> {
        let file = File::open(path)
            .await
            .context(format!("Failed to open file: {}", path.display()))?;

        let reader = BufReader::new(file);
        let mut lines = reader.lines();
        let mut parser = LogParser::new();
        let mut events = Vec::new();

        while let Some(line) = lines.next_line().await? {
            if let Some(event) = parser.parse_line(&line) {
                events.push(event);
            }
        }

        Ok(events)
    }
}
