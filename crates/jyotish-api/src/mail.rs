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

/// The mailer the config asks for: Resend with `resend_api_key`, otherwise
/// stdout. (Resend arrives with the sign-up endpoint.)
pub fn from_config(_config: &crate::Config) -> std::sync::Arc<dyn Mailer> {
    std::sync::Arc::new(StdoutMailer)
}
