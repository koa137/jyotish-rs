//! # jyotish-core
//!
//! Core calculation engine for Vedic (jyotish) astrology.
//!
//! This crate is intentionally free of any UI or I/O concerns so that the
//! astronomical and astrological logic can be verified in isolation against
//! known reference charts. Higher layers (e.g. the Tauri desktop app) depend
//! on this crate for all computation.
//!
//! ## Status
//!
//! Early scaffolding. The domain primitives below (grahas, rashis,
//! nakshatras, ayanamsa) are in place and tested. Ephemeris integration
//! (Swiss Ephemeris) and derived calculations (vargas, dashas, ashtakavarga)
//! are planned — see the repository roadmap.

pub mod angle;
pub mod arudha;
pub mod ashtakavarga;
pub mod aspect;
pub mod ayanamsa;
pub mod badhaka;
pub mod bhava;
pub mod calendar;
pub mod chakra;
pub mod chara_karaka;
pub mod compare;
pub mod conditional;
pub mod dasha;
pub mod deities;
pub mod details;
pub mod dignity;
pub mod friendship;
pub mod gochara;
pub mod graha;
pub mod graha_dasha;
pub mod jaimini;
pub mod jaimini_dasha;
pub mod jaimini_strength;
pub mod nakshatra;
pub mod panchanga;
pub mod raman;
pub mod rashi;
pub mod rasi_dasha;
pub mod shadbala;
pub mod tajaka;
pub mod varga;
pub mod yogas;

pub use angle::normalize_degrees;
pub use arudha::{
    bhava_arudha_longitudes, bhava_arudha_longitudes_with, bhava_arudhas, bhava_arudhas_with,
    varga_arudhas_from_rasi, ArudhaOptions,
};
pub use ashtakavarga::{ashtakavarga, ashtakavarga_with, Ashtakavarga, AshtakavargaOptions};
pub use aspect::{drishti_percent, drishti_virupas};
pub use ayanamsa::Ayanamsa;
pub use badhaka::{badhaka, Badhaka};
pub use calendar::Calendar;
pub use chara_karaka::{chara_karakas, karaka_full_name, KarakaScheme};
pub use compare::{
    analyze_retrograde, analyze_varga, bhava_chalit, cell, house_of, shift_of, Body, BodyCells, BodyPlacement,
    Cell, ConjCell, MetricTables, VargaPlacements, ANALYZED_BODIES, RETRO_GRAHAS,
};
pub use dasha::{
    scheme_by_name, vimshottari, vimshottari_with, DashaPeriod, DashaScheme, DashaSpan, MahaDasha, Reckoning,
    TrueDasha, SCHEMES,
};
pub use dignity::{dignity, is_combust, Dignity};
pub use friendship::{compound_relationship, Relationship};
pub use gochara::{gochara_from_moon, GocharaResult};
pub use graha::Graha;
pub use nakshatra::{Nakshatra, NakshatraPosition};
pub use panchanga::{karana, tithi, yoga, Karana, Paksha, Tithi, Vara, Yoga};
pub use rashi::{Element, Rashi};
pub use rasi_dasha::{chara, chara_parasara, narayana, RasiAntar, RasiMaha};
pub use varga::{varga_position, varga_position_with, Varga, VargaOptions, VargaPosition};
