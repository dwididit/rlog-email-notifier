# Rust Log Email Notifier

A Rust CLI tool that watches Spring Boot log files in real-time, detects stack traces, and sends email alerts.

## Features

- Real-time log file monitoring (tail mode)
- Detects ERROR and WARN level logs with stack traces
- Extracts root cause from "Caused by:" exceptions
- Sends email alerts via SMTP
- Deduplication to avoid duplicate alerts
- Dry-run mode for testing

## Installation

```bash
cargo build --release
```

The binary will be available at `target/release/rlog-email-notifier`

## Configuration

Copy `config.toml` and update with your settings:

```toml
[watch]
file = "/path/to/your/app.log"

[email]
smtp_server = "smtp.gmail.com"
smtp_port = 587
username = "your-email@gmail.com"
password = "your-app-password"
from = "your-email@gmail.com"
to = "recipient@example.com"
```

For Gmail, use an [App Password](https://support.google.com/accounts/answer/185833).

## Usage

Run with default config file (`config.toml`):

```bash
cargo run
```

Specify custom config:

```bash
cargo run -- --config /path/to/config.toml
```

Dry-run mode (no emails sent):

```bash
cargo run -- --dry-run
```

## Quick Demo

Run the interactive demo to see it in action:

```bash
./simple-demo.sh
```

This will:
1. Create a test log file
2. Start the notifier in dry-run mode
3. Simulate errors being written to the log
4. Show real-time detection and alerts

## Testing

Run unit and integration tests:

```bash
cargo test
```

## Project Structure

```
rlog-email-notifier/
├── Cargo.toml          # Dependencies
├── config.toml         # Configuration
├── README.md           # Documentation
└── src/
    ├── main.rs         # Entry point
    ├── config.rs       # Config loading
    ├── model.rs        # Data structures
    ├── parser.rs       # Log parsing
    ├── watcher.rs      # File watching
    ├── email.rs        # Email sending
    ├── utils.rs        # Helper functions
    └── tests.rs        # Integration tests
```

## Production Deployment

### Quick Deploy (Linux Server)

**1. Build release binary:**
```bash
cargo build --release
```

**2. Copy to server:**
```bash
scp target/release/rlog-email-notifier user@server:/opt/rlog-notifier/
scp config.toml.example user@server:/opt/rlog-notifier/config.toml
```

**3. Configure:**
```bash
ssh user@server
cd /opt/rlog-notifier
nano config.toml  # Set your Spring Boot log path
```

**4. Run as systemd service:**
```bash
sudo cp rlog-notifier.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable rlog-notifier
sudo systemctl start rlog-notifier
```

**5. Verify:**
```bash
sudo systemctl status rlog-notifier
```

See [deploy-guide.md](deploy-guide.md) for complete deployment instructions, Docker setup, and troubleshooting.

## How It Works in Production

```
┌──────────────────┐
│  Spring Boot App │
│        │         │
│        ▼         │
│    app.log       │ ← Your application logs here
└────────┬─────────┘
         │ watches (tail -f)
         ▼
┌──────────────────┐
│ Rust Log Notifier│ ← This tool
│  (5-10MB RAM)    │
└────────┬─────────┘
         │ sends email when ERROR/WARN detected
         ▼
    📧 Your Inbox
```

**Performance:** ~0.1% CPU, 5-10MB RAM, zero impact on Spring Boot

## License

MIT
