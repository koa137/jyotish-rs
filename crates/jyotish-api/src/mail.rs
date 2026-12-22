//! Sending API keys by email.

use std::sync::Mutex;

/// Something that can send a plain-text email.
pub trait Mailer: Send + Sync {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String>;
}

/// Prints messages to stdout instead of sending them: for development and
/// self-hosting without an email service.
pub struct StdoutMailer;

impl Mailer for StdoutMailer {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        println!("── email to {to}: {subject} ──\n{body}\n──");
        Ok(())
    }
}

/// Keeps messages in memory, for tests: `(to, subject, body)`.
#[derive(Default)]
pub struct CaptureMailer(pub Mutex<Vec<(String, String, String)>>);

impl Mailer for CaptureMailer {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).push((to.into(), subject.into(), body.into()));
        Ok(())
    }
}

/// Sends through [Resend](https://resend.com)'s HTTP API.
pub struct ResendMailer {
    pub api_key: String,
    pub from: String,
}

impl Mailer for ResendMailer {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        let res = reqwest::blocking::Client::new()
            .post("https://api.resend.com/emails")
            .bearer_auth(&self.api_key)
            .timeout(std::time::Duration::from_secs(15))
            .json(&serde_json::json!({ "from": self.from, "to": [to], "subject": subject, "text": body }))
            .send()
            .map_err(|e| format!("Resend request failed: {}", e.without_url()))?;
        if res.status().is_success() {
            Ok(())
        } else {
            Err(format!("Resend answered {}", res.status()))
        }
    }
}

/// The mailer the config asks for: Resend with `resend_api_key`, otherwise
/// stdout.
pub fn from_config(config: &crate::Config) -> std::sync::Arc<dyn Mailer> {
    match &config.resend_api_key {
        Some(key) => std::sync::Arc::new(ResendMailer { api_key: key.clone(), from: config.email_from.clone() }),
        None => std::sync::Arc::new(StdoutMailer),
    }
}
