use lettre::{Message, SmtpTransport, Transport};
use lettre::message::Mailbox;
use lettre::transport::smtp::authentication::Credentials;
use anyhow::{Context, Result};
use crate::config::EmailConfig;
use crate::model::LogEvent;

pub struct EmailSender {
    mailer: SmtpTransport,
    from: String,
    to: String,
}

impl EmailSender {
    pub fn new(cfg: EmailConfig) -> Result<Self> {
        let creds = Credentials::new(
            cfg.username.clone(),
            cfg.password.clone(),
        );

        let mailer = SmtpTransport::starttls_relay(&cfg.smtp_server)
            .context("Failed to create SMTP transport")?
            .credentials(creds)
            .port(cfg.smtp_port)
            .build();

        Ok(Self {
            mailer,
            from: cfg.from,
            to: cfg.to,
        })
    }

    pub fn send_alert(&self, event: &LogEvent) -> Result<()> {
        let body = self.format_email_body(event);

        let from_with_name = format!("Log Notifier <{}>", self.from);

        let email = Message::builder()
            .from(from_with_name.parse::<Mailbox>()
                .context("Failed to parse from address")?)
            .to(self.to.parse::<Mailbox>()
                .context("Failed to parse to address")?)
            .subject(format!("[LOG ALERT] {} - {}", event.level, event.logger))
            .body(body)
            .context("Failed to build email message")?;

        self.mailer.send(&email)
            .context("Failed to send email")?;

        Ok(())
    }

    fn format_email_body(&self, event: &LogEvent) -> String {
        let mut body = String::new();

        body.push_str("Log Alert Notification\n");
        body.push_str("----------------------\n\n");
        body.push_str(&format!("Timestamp: {}\n", event.timestamp));
        body.push_str(&format!("Level: {}\n", event.level));
        body.push_str(&format!("Logger: {}\n", event.logger));
        body.push_str(&format!("Message: {}\n\n", event.message));

        if let Some(ref root_cause) = event.root_cause {
            body.push_str("Root Cause:\n");
            body.push_str(&format!("{}\n\n", root_cause));
        }

        if !event.stacktrace.is_empty() {
            body.push_str(&format!("Stacktrace ({} lines):\n", event.stacktrace.len()));
            body.push_str("-------------------\n");
            for line in &event.stacktrace {
                body.push_str(line);
                body.push('\n');
            }
        }

        body
    }
}
