use std::path::Path;
use std::time::Duration;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader, AsyncSeekExt};
use anyhow::{Context, Result};
use crate::model::LogEvent;
use crate::parser::LogParser;

pub struct LogWatcher {
    path: String,
}

impl LogWatcher {
    pub fn new(path: String) -> Self {
        Self { path }
    }

    pub async fn start<F>(&self, mut on_error: F) -> Result<()>
    where
        F: FnMut(&LogEvent) -> Result<()>,
    {
        let path = Path::new(&self.path);

        if !path.exists() {
            anyhow::bail!("Log file does not exist: {}", self.path);
        }

        println!("Starting to watch log file: {}", self.path);

        let mut file = File::open(path)
            .await
            .context("Failed to open log file")?;

        file.seek(std::io::SeekFrom::End(0))
            .await
            .context("Failed to seek to end of file")?;

        let mut reader = BufReader::new(file);
        let mut parser = LogParser::new();
        let mut line = String::new();

        loop {
            line.clear();
            let bytes_read = reader.read_line(&mut line)
                .await
                .context("Failed to read line from log file")?;

            if bytes_read > 0 {
                if let Some(event) = parser.parse_line(&line) {
                    if let Err(e) = on_error(&event) {
                        eprintln!("Error processing log event: {}", e);
                    }
                }
            } else {
                tokio::time::sleep(Duration::from_millis(100)).await;

                let metadata = tokio::fs::metadata(path)
                    .await
                    .context("Failed to get file metadata")?;

                let current_pos = reader.stream_position()
                    .await
                    .context("Failed to get current position")?;

                if metadata.len() < current_pos {
                    println!("File truncated, reopening...");
                    let mut new_file = File::open(path)
                        .await
                        .context("Failed to reopen log file")?;
                    new_file.seek(std::io::SeekFrom::Start(0))
                        .await
                        .context("Failed to seek to start of file")?;
                    reader = BufReader::new(new_file);
                }
            }
        }
    }
}
