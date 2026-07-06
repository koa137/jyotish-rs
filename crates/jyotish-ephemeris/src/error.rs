//! Error type for the ephemeris layer.

use jyotish_core::Ayanamsa;
use std::fmt;

/// Errors that can arise while computing ephemeris data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EphemerisError {
    /// The Swiss Ephemeris backend reported a failure (e.g. a body needing a
    /// data file that is not installed, or a polar-region house computation).
    Backend(String),
    /// The requested ayanamsa is not supported by the current backend.
    ///
    /// `sweph` 0.2 exposes Fagan–Bradley, Lahiri, De Luce, Raman, and
    /// Krishnamurti; other schemes (e.g. True Chitra Paksha) are not yet
    /// selectable through it.
    UnsupportedAyanamsa(Ayanamsa),
}

impl fmt::Display for EphemerisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EphemerisError::Backend(msg) => write!(f, "ephemeris backend error: {msg}"),
            EphemerisError::UnsupportedAyanamsa(a) => {
                write!(f, "ayanamsa not supported by the current backend: {a}")
            }
        }
    }
}

impl std::error::Error for EphemerisError {}

impl From<sweph::Error> for EphemerisError {
    fn from(e: sweph::Error) -> Self {
        EphemerisError::Backend(e.message().to_string())
    }
}
