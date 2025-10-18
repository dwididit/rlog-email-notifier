# Production Deployment Guide - Single Server Setup

## Overview

Deploy both Spring Boot and Rust Log Notifier on the **same server**. They work independently:
- Spring Boot writes logs to a file
- Rust Notifier watches that file and sends email alerts

**No integration code needed** - they just share a log file!

---

## 1. Prepare Your Server

Your server will run:
```
┌─────────────────────────────────┐
│  Your Production Server         │
│                                  │
│  Spring Boot App (port 8080)    │
│         ↓                        │
│  /var/log/myapp/app.log          │
│         ↓ (watched by)           │
│  Rust Log Notifier               │
│         ↓                        │
│    Sends Emails                  │
└─────────────────────────────────┘
```

---

## 2. Configure Spring Boot Logging

First, make sure your Spring Boot app writes logs to a file.

**Add to `application.properties`:**
```properties
# Log file location
logging.file.name=/var/log/myapp/app.log

# Log retention
logging.file.max-size=100MB
logging.file.max-history=30
logging.logback.rollingpolicy.clean-history-on-start=true

# Log format (important for parser)
logging.pattern.file=%d{yyyy-MM-dd HH:mm:ss} %-5level %logger{36} - %msg%n
```

**Deploy your Spring Boot app as usual:**
```bash
java -jar myapp.jar
# or with systemd, docker, etc.
```

---

## 3. Build Rust Notifier

On your **local machine**:

```bash
# Build optimized binary
cargo build --release

# Binary will be at: target/release/rlog-email-notifier
```

---

## 4. Deploy Notifier to Server

**Copy files to server:**

```bash
# Create directory on server
ssh user@yourserver 'mkdir -p /opt/rlog-notifier'

# Copy binary
scp target/release/rlog-email-notifier user@yourserver:/opt/rlog-notifier/

# Copy config template
scp config.toml.example user@yourserver:/opt/rlog-notifier/config.toml
```

---

## 5. Configure Notifier on Server

**SSH to your server:**
```bash
ssh user@yourserver
cd /opt/rlog-notifier
```

**Edit config.toml:**
```bash
nano config.toml
```

**Update the configuration:**
```toml
[watch]
file = "/var/log/myapp/app.log"  # IMPORTANT: Match your Spring Boot log path

[email]
smtp_server = "smtp-relay.brevo.com"
smtp_port = 587
username = "YOUR_BREVO_LOGIN"
password = "YOUR_BREVO_API_KEY"
from = "alerts@yourdomain.com"
to = "your-email@example.com"
```

**Make binary executable:**
```bash
chmod +x /opt/rlog-notifier/rlog-email-notifier
```

---

## 6. Run as Systemd Service (Auto-Start on Boot)

**Create systemd service file:**

```bash
sudo nano /etc/systemd/system/rlog-notifier.service
```

**Add this content:**

```ini
[Unit]
Description=Rust Log Email Notifier
After=network.target

[Service]
Type=simple
User=youruser
WorkingDirectory=/opt/rlog-notifier
ExecStart=/opt/rlog-notifier/rlog-email-notifier
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal

# Optional: Resource limits
LimitNOFILE=65536
MemoryLimit=512M

[Install]
WantedBy=multi-user.target
```

**Start the service:**

```bash
# Reload systemd
sudo systemctl daemon-reload

# Enable auto-start on boot
sudo systemctl enable rlog-notifier

# Start now
sudo systemctl start rlog-notifier

# Check status
sudo systemctl status rlog-notifier
```

You should see:
```
● rlog-notifier.service - Rust Log Email Notifier
   Active: active (running)
   ...
   Starting to watch log file: /var/log/myapp/app.log
```

**View real-time logs:**
```bash
sudo journalctl -u rlog-notifier -f
```

---

## 7. Fix File Permissions (If Needed)

Make sure the notifier can read your Spring Boot logs:

```bash
# Option 1: Add user to same group
sudo usermod -a -G springboot-group notifier-user

# Option 2: Set proper permissions
sudo chmod 644 /var/log/myapp/app.log
sudo chown springboot-user:log-readers /var/log/myapp/app.log
sudo usermod -a -G log-readers notifier-user
```

---

## 8. Test the Setup

**Both Spring Boot and Rust Notifier are now running on the same server!**

### Test 1: Verify it's watching
```bash
sudo systemctl status rlog-notifier
# Should show: "Starting to watch log file"
```

### Test 2: Trigger a test error in Spring Boot
```java
@RestController
public class TestController {

    private static final Logger logger = LoggerFactory.getLogger(TestController.class);

    @GetMapping("/test-error-alert")
    public String testAlert() {
        logger.error("Test error alert from API endpoint");
        throw new RuntimeException("This is a test error to verify email notifications");
    }
}
```

Call the endpoint:
```bash
curl http://yourserver:8080/test-error-alert
```

Check your email!

---

## 9. Log Rotation Compatibility

The notifier handles log rotation automatically. No extra configuration needed.

Works with:
- `logrotate` (Linux)
- Spring Boot's built-in rotation
- Manual log truncation

---

## 10. Daily Operations

### Check if running:
```bash
sudo systemctl is-active rlog-notifier
```

### View recent logs:
```bash
sudo journalctl -u rlog-notifier --since "1 hour ago"
```

### Restart if needed:
```bash
sudo systemctl restart rlog-notifier
```

---

## 11. Production Best Practices

### Email Configuration
- Use a **dedicated email** for alerts (not personal)
- Set up **email filters** for log alerts
- Consider **Slack/Discord webhooks** instead of email
- Use **PagerDuty** integration for critical errors

### Performance
- Notifier uses ~5-10MB RAM
- CPU usage: negligible (~0.1%)
- No impact on Spring Boot performance

### Security
- Store config in `/etc/rlog-notifier/` with restricted permissions:
  ```bash
  sudo chmod 600 /etc/rlog-notifier/config.toml
  ```
- Use environment variables for sensitive data
- Rotate SMTP passwords regularly

---

## 12. Complete Server Setup Summary

**Your single server now runs:**

1. **Spring Boot Application**
   - Runs on port 8080 (or your configured port)
   - Writes logs to `/var/log/myapp/app.log`
   - Managed by systemd/docker/manual

2. **Rust Log Notifier**
   - Watches `/var/log/myapp/app.log`
   - Sends email when ERROR/WARN detected
   - Runs as systemd service
   - Auto-starts on boot

**They work independently - no code changes needed!**

---

## 13. Multiple Spring Boot Apps on Same Server

If you have multiple apps on one server:

```bash
# App 1
/var/log/app1/app.log → Notifier 1 (port: config1.toml)

# App 2
/var/log/app2/app.log → Notifier 2 (port: config2.toml)
```

Run multiple notifier instances:

```bash
# Copy service file
sudo cp /etc/systemd/system/rlog-notifier.service /etc/systemd/system/rlog-notifier-app2.service

# Edit to use different config
sudo nano /etc/systemd/system/rlog-notifier-app2.service
# Change: ExecStart=/opt/rlog-notifier/rlog-email-notifier --config /opt/rlog-notifier/app2.toml

# Start both
sudo systemctl enable rlog-notifier-app2
sudo systemctl start rlog-notifier-app2
```

---

## 14. Troubleshooting

### Notifier not detecting errors
```bash
# Check file permissions
ls -la /var/log/myapp/app.log

# Check if file exists
cat /var/log/myapp/app.log

# Verify config
cat /opt/rlog-notifier/config.toml
```

### Emails not sending
```bash
# Test SMTP directly
telnet smtp-relay.brevo.com 587

# Check notifier logs for errors
sudo journalctl -u rlog-notifier | grep -i error
```

### High memory usage
```bash
# Check status
systemctl status rlog-notifier

# Restart service
sudo systemctl restart rlog-notifier
```

---

## 15. Alternative: Docker Deployment (Optional)

If your Spring Boot app runs in Docker:

Create `Dockerfile`:

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/rlog-email-notifier /usr/local/bin/
COPY config.toml /etc/rlog-notifier/config.toml
CMD ["rlog-email-notifier", "--config", "/etc/rlog-notifier/config.toml"]
```

Run with Docker:
```bash
docker run -d \
  --name rlog-notifier \
  -v /var/log/myapp:/logs:ro \
  -v ./config.toml:/etc/rlog-notifier/config.toml:ro \
  --restart unless-stopped \
  rlog-notifier:latest
```

**Docker Compose (Spring Boot + Notifier on same server):**

```yaml
version: '3.8'
services:
  springboot-app:
    image: your-spring-boot-app
    volumes:
      - app-logs:/var/log/myapp

  log-notifier:
    image: rlog-notifier
    volumes:
      - app-logs:/logs:ro
      - ./config.toml:/etc/config.toml:ro
    depends_on:
      - springboot-app
    restart: unless-stopped

volumes:
  app-logs:
```

---

## Quick Reference

### Deployment Checklist

- [ ] Spring Boot configured to write logs to file
- [ ] Rust notifier binary copied to `/opt/rlog-notifier/`
- [ ] `config.toml` configured with correct log path
- [ ] File permissions set (notifier can read log file)
- [ ] Systemd service created and enabled
- [ ] Service started successfully
- [ ] Test error generated and email received

### Daily Commands

```bash
# Check if notifier is running
sudo systemctl status rlog-notifier

# View live logs
sudo journalctl -u rlog-notifier -f

# Restart notifier
sudo systemctl restart rlog-notifier

# Stop notifier
sudo systemctl stop rlog-notifier
```

---

## Summary - Single Server Deployment

**Simple 5-step process:**
1. ✅ Configure Spring Boot to log to file
2. ✅ Build and copy Rust notifier to server
3. ✅ Configure notifier with log path
4. ✅ Run as systemd service
5. ✅ Done! Get instant email alerts

**Both apps run on the SAME server:**
- Spring Boot does its job
- Rust notifier watches the log file
- No code changes needed
- Zero performance impact
- ~5-10MB RAM for notifier
