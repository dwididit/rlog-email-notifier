mod config;
mod email;
mod model;
mod parser;
mod utils;
mod watcher;
mod scanner;

#[cfg(test)]
mod tests;

use anyhow::Result;
use std::env;
use std::collections::HashSet;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    println!("Rust Log Email Notifier v0.1.0\n");

    // Check mode
    if args.len() > 1 && args[1] == "--watch" {
        // Watch mode (real-time monitoring)
        run_watch_mode(&args).await?;
    } else if args.len() > 1 && args[1] == "scan" {
        // Explicit scan mode (for backwards compatibility)
        run_scan_mode(&args[2..]).await?;
    } else {
        // Default: scan mode
        run_scan_mode(&args[1..]).await?;
    }

    Ok(())
}

async fn run_scan_mode(args: &[String]) -> Result<()> {
    let pattern = if args.is_empty() {
        "*.log" // Default: scan all .log files in current directory
    } else {
        &args[0]
    };

    println!("Scan Mode: Analyzing log files matching '{}'", pattern);
    println!("{}\n", "=".repeat(60));

    let scanner = scanner::LogScanner::new(pattern)?;
    let results = scanner.scan().await?;

    if results.is_empty() {
        println!("No errors or warnings found in log files.");
        return Ok(());
    }

    let mut total_events = 0;

    for (file_path, events) in results {
        println!("\n{}", "─".repeat(60));
        println!("File: {}", file_path);
        println!("{}", "─".repeat(60));
        println!("Found {} error(s)/warning(s)\n", events.len());

        for (idx, event) in events.iter().enumerate() {
            println!("{}. {}", idx + 1, utils::format_log_event(event));
            println!();
            total_events += 1;
        }
    }

    println!("{}", "=".repeat(60));
    println!("Summary: Found {} total error(s)/warning(s)", total_events);

    Ok(())
}

async fn run_watch_mode(args: &[String]) -> Result<()> {
    let config_path = if args.len() > 1 && args[1] == "--config" && args.len() > 2 {
        &args[2]
    } else {
        "config.toml"
    };

    let dry_run = args.iter().any(|arg| arg == "--dry-run");

    println!("Watch Mode: Real-time log monitoring");
    println!("Loading configuration from: {}", config_path);

    let cfg = config::Config::load(config_path)?;

    let email_sender = if !dry_run {
        Some(email::EmailSender::new(cfg.email.clone())?)
    } else {
        println!("Running in DRY RUN mode - emails will not be sent");
        None
    };

    let watcher = watcher::LogWatcher::new(cfg.watch.file.clone());

    let mut seen_events = HashSet::new();

    println!("Watching log file: {}", cfg.watch.file);
    println!("Press Ctrl+C to stop\n");

    watcher.start(|event| {
        let signature = event.signature();

        if seen_events.contains(&signature) {
            return Ok(());
        }

        seen_events.insert(signature.clone());

        println!("{}", utils::format_log_event(event));

        if let Some(ref sender) = email_sender {
            sender.send_alert(event)?;
            println!("Email alert sent!");
        } else {
            println!("[DRY RUN] Would have sent email alert");
        }

        Ok(())
    }).await?;

    Ok(())
}
