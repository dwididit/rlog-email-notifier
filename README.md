# Rust Log Email Notifier

A Rust CLI tool for Spring Boot logs with **two workflows**:
1. **Scan Mode**: Analyze downloaded .log files from production servers offline
2. **Watch Mode**: Real-time monitoring with email alerts for live servers

## Use Cases

### 📥 Scan Mode (Offline Analysis)
Perfect for debugging production issues:
- Download .log files from AWS EC2, Kubernetes, or any server
- Quickly scan all ERROR and WARN stack traces
- No configuration needed
- Works offline on your local machine

### 🔍 Watch Mode (Real-time Monitoring)
For continuous production monitoring:
- Tail log files in real-time
- Auto-send email alerts on errors
- Deduplication to avoid spam
- Runs as a service on your server

## Features

- Detects ERROR and WARN level logs with stack traces
- Extracts root cause from "Caused by:" exceptions
- Sends email alerts via SMTP (watch mode)
- Deduplication to avoid duplicate alerts
- Dry-run mode for testing
- Fast and lightweight (~5-10MB RAM)

## Installation

```bash
cargo build --release
```

The binary will be available at `target/release/rlog`

**Optional:** Copy to PATH for easy access from anywhere:
```bash
sudo cp target/release/rlog /usr/local/bin/
```

## Configuration

**Note:** Configuration is only needed for **watch mode**. Scan mode works without any config!

For watch mode, copy `config.toml` and update with your settings:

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

### Quick Start (Scan Mode)

Perfect for analyzing log files downloaded from production servers:

```bash
# Just run 'rlog' - automatically scans all .log files in current directory
rlog

# Scan a specific file
rlog app.log

# Scan files matching a pattern
rlog "logs/*.log"
```

**Common workflows:**

```bash
# Workflow 1: Download from AWS EC2
scp -i key.pem ec2-user@ec2-xx-xx-xx.compute.amazonaws.com:/opt/myapp/logs/application.log ~/Downloads/
cd ~/Downloads
rlog application.log

# Workflow 2: Download from Elastic Beanstalk
eb logs --all > app.log
rlog app.log

# Workflow 3: Download from any server
scp user@prod-server:/var/log/spring-boot/app.log ~/Downloads/
cd ~/Downloads
rlog
```

**Typical log locations on AWS EC2:**
- `/opt/myapp/logs/application.log`
- `/var/log/tomcat/catalina.out`
- `/home/ec2-user/myapp/logs/`

That's it! Super simple.

### Watch Mode (Real-time Monitoring)

For continuous monitoring (requires config.toml):

```bash
# Watch mode with config file
rlog --watch

# With custom config
rlog --watch --config /path/to/config.toml

# Dry-run mode (no emails sent)
rlog --watch --dry-run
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
    ├── main.rs         # Entry point & CLI
    ├── config.rs       # Config loading
    ├── model.rs        # Data structures
    ├── parser.rs       # Log parsing
    ├── watcher.rs      # Real-time file watching
    ├── scanner.rs      # Offline log scanning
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

## How It Works

### Scan Mode (Offline)
```
📥 Download .log from server
         ↓
    rlog app.log
         ↓
📊 See all errors & stack traces
```

### Watch Mode (Production)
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
