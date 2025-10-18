mod config;
mod email;
mod model;
mod parser;
mod utils;
mod watcher;

#[cfg(test)]
mod tests;

use anyhow::Result;
use std::env;
use std::collections::HashSet;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    let config_path = if args.len() > 1 && args[1] == "--config" && args.len() > 2 {
        &args[2]
    } else {
        "config.toml"
    };

    let dry_run = args.iter().any(|arg| arg == "--dry-run");

    println!("Rust Log Email Notifier v0.1.0");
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
