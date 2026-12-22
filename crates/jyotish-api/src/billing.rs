//! Stripe billing: verify webhook signatures and apply subscription events to
//! the key store.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

/// How far a signature's timestamp may be from now, in seconds.
const TOLERANCE: i64 = 300;

/// The `v1` signature of `body` at time `t`: hex HMAC-SHA256 of `"{t}.{body}"`.
pub fn sign(secret: &str, t: i64, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes any key length");
    mac.update(format!("{t}.").as_bytes());
    mac.update(body);
    mac.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

/// Check a `Stripe-Signature` header (`t=…,v1=…[,v1=…]`) for `body`: any
/// `v1` must match, compared in constant time, and `t` must be within five
/// minutes of `now`.
pub fn verify(secret: &str, header: &str, body: &[u8], now: i64) -> Result<(), String> {
    let mut t = None;
    let mut sigs = Vec::new();
    for part in header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", v)) => t = v.parse::<i64>().ok(),
            Some(("v1", v)) => sigs.push(v.to_string()),
            _ => {}
        }
    }
    let t = t.ok_or("The Stripe-Signature header has no timestamp.")?;
    if sigs.is_empty() {
        return Err("The Stripe-Signature header has no v1 signature.".into());
    }
    if (now - t).abs() > TOLERANCE {
        return Err("The Stripe signature's timestamp is too far from now.".into());
    }
    let expected = sign(secret, t, body);
    if sigs.iter().any(|s| s.as_bytes().ct_eq(expected.as_bytes()).into()) {
        Ok(())
    } else {
        Err("The Stripe signature doesn't match.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "whsec_test";
    const BODY: &[u8] = br#"{"id":"evt_1"}"#;

    fn header(t: i64, body: &[u8]) -> String {
        format!("t={t},v1={}", sign(SECRET, t, body))
    }

    #[test]
    fn a_valid_signature_is_accepted() {
        assert!(verify(SECRET, &header(1000, BODY), BODY, 1000).is_ok());
        assert!(verify("whsec_other", &header(1000, BODY), BODY, 1000).is_err());
    }

    #[test]
    fn tampered_body_is_rejected() {
        assert!(verify(SECRET, &header(1000, BODY), br#"{"id":"evt_2"}"#, 1000).is_err());
    }

    #[test]
    fn any_v1_signature_may_match() {
        let h = format!("t=1000,v1={},v1={}", "00".repeat(32), sign(SECRET, 1000, BODY));
        assert!(verify(SECRET, &h, BODY, 1000).is_ok());
        let h = format!("t=1000,v0=abc,v1={}", sign(SECRET, 1000, BODY));
        assert!(verify(SECRET, &h, BODY, 1000).is_ok());
    }

    #[test]
    fn stale_or_future_timestamps_are_rejected() {
        assert!(verify(SECRET, &header(1000, BODY), BODY, 1301).is_err());
        assert!(verify(SECRET, &header(1301, BODY), BODY, 1000).is_err());
        assert!(verify(SECRET, &header(1000, BODY), BODY, 1300).is_ok());
    }

    #[test]
    fn missing_or_malformed_headers_are_rejected() {
        for h in ["", "v1=abcd", "t=1000", "t=x,v1=00", "t=1000,v1=zz"] {
            assert!(verify(SECRET, h, BODY, 1000).is_err(), "{h}");
        }
    }
}
