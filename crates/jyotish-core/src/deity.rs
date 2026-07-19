//! D60 (Shashtiamsa) presiding deities.
//!
//! Each of a sign's sixty 0.5° divisions has a presiding deity. For odd signs
//! (Aries, Gemini, …) the list runs forward; for even signs it runs in reverse.
//! The deity is a pure function of a planet's D1 sidereal longitude. Mirrors the
//! desktop `deities.ts` D60 scheme so the two agree.

/// The sixty D60 deities in odd-sign order (division 1 … 60). Some names recur.
#[rustfmt::skip]
pub const D60_ODD: [&str; 60] = [
    "Ghora", "Rakshasa", "Deva", "Kubera", "Yaksha", "Kinner", "Bhrasta",
    "Kulaghna", "Garala", "Agni", "Maya", "Pretpurish", "Apampathy", "Devganesh",
    "Kaal", "Ahibhag", "Amrita", "Indu", "Mridu", "Komal", "Herambh", "Brahma",
    "Vishnu", "Maheswara", "Dev", "Ardra", "Kalinash", "Kshitees", "Kamlakar",
    "Gulika", "Mrityu", "Kaal", "Devagni", "Ghora", "Yama", "Kantaka", "Sudha",
    "Amrita", "Poorna Chandra", "Visha dhagdha", "Kulnash", "Vanskshya", "Utpata",
    "Kala", "Somya", "Komal", "Sheetal", "Drastakaral", "Chandramukhi", "Praveen",
    "Kaalpavaka", "Dandayudha", "Nirmal", "Somya", "Kroor", "Atisheetal", "Amrita",
    "Payodhi", "Bhraman", "Indurekha",
];

/// The distinct D60 deity names, in first-appearance order — the bucket space
/// for aggregating deities (recurring names collapse to one).
pub fn d60_deities() -> Vec<&'static str> {
    let mut unique: Vec<&'static str> = Vec::new();
    for &name in D60_ODD.iter() {
        if !unique.contains(&name) {
            unique.push(name);
        }
    }
    unique
}

/// The D60 division (0-based, 0…59) for a D1 sidereal longitude — resolved
/// through the even-sign reversal, so it indexes [`D60_ODD`] directly.
fn d60_division(d1_longitude: f64) -> usize {
    let lon = d1_longitude.rem_euclid(360.0);
    let sign = (lon / 30.0).floor() as usize;
    let deg_in_sign = lon - sign as f64 * 30.0;
    let idx = ((deg_in_sign * 2.0).floor() as usize).min(59);
    if sign % 2 == 0 {
        idx // odd sign: forward
    } else {
        59 - idx // even sign: reversed
    }
}

/// The D60 presiding-deity name for a D1 sidereal longitude.
pub fn d60_deity(d1_longitude: f64) -> &'static str {
    D60_ODD[d60_division(d1_longitude)]
}

/// The D60 deity for a D1 longitude, as an index into `deities` (from
/// [`d60_deities`]).
pub fn d60_deity_index(d1_longitude: f64, deities: &[&str]) -> usize {
    let name = d60_deity(d1_longitude);
    deities.iter().position(|&d| d == name).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_sign_runs_forward_even_reversed() {
        // 0° Aries (odd) → division 0 → Ghora.
        assert_eq!(d60_deity(0.0), "Ghora");
        // Just past 0.5° Aries → division 1 → Rakshasa.
        assert_eq!(d60_deity(0.6), "Rakshasa");
        // 0° Taurus (even, sign 1) → reversed → division 59 → Indurekha.
        assert_eq!(d60_deity(30.0), "Indurekha");
        // Late Taurus (29.9°) → idx 59 → reversed 0 → Ghora.
        assert_eq!(d60_deity(59.9), "Ghora");
    }

    #[test]
    fn deities_are_unique_and_indexable() {
        let ds = d60_deities();
        // Recurring names (Ghora, Kaal, Amrita, Komal, Somya) collapse.
        assert!(ds.len() < 60 && ds.len() > 40);
        assert_eq!(ds.iter().filter(|&&n| n == "Ghora").count(), 1);
        // The index of 0° Aries's deity resolves to "Ghora".
        let i = d60_deity_index(0.0, &ds);
        assert_eq!(ds[i], "Ghora");
    }
}
