//! Offline city search for jyotish-rs.
//!
//! Resolves a place name to coordinates and an **IANA time zone**, so a user
//! can pick a birthplace instead of hand-entering latitude, longitude, and a
//! zone string. The dataset is embedded in the binary — no network, no runtime
//! files, works the same in tests and in the shipped app.
//!
//! ## Data
//!
//! Derived from [GeoNames](https://www.geonames.org/) `cities500` (places with
//! population > 500, ~235k entries), licensed **CC BY 4.0**. Each record
//! carries the city name, region (admin1) and country names, coordinates, IANA
//! time zone, and population (used to rank results). The dataset is embedded
//! gzip-compressed and decompressed once on first use.
//!
//! ```
//! let hits = jyotish_geo::search("tokyo", 5);
//! assert_eq!(hits[0].name, "Tokyo");
//! assert_eq!(hits[0].timezone, "Asia/Tokyo");
//! ```

use flate2::read::GzDecoder;
use std::io::Read;
use std::sync::OnceLock;

/// A populated place: where it is and which time zone it keeps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct City {
    /// City name (with diacritics), for display.
    pub name: &'static str,
    /// Region / first-level administrative division (may be empty).
    pub region: &'static str,
    /// Country name (may be empty).
    pub country: &'static str,
    /// Latitude in degrees, north positive.
    pub latitude: f64,
    /// Longitude in degrees, east positive.
    pub longitude: f64,
    /// IANA time-zone identifier, e.g. `"Asia/Kolkata"`.
    pub timezone: &'static str,
    /// Population — larger places rank higher in search.
    pub population: u32,
}

impl City {
    /// A human-readable label: `"Name, Region, Country"`, omitting empty parts.
    pub fn label(&self) -> String {
        match (self.region.is_empty(), self.country.is_empty()) {
            (false, false) => format!("{}, {}, {}", self.name, self.region, self.country),
            (true, false) => format!("{}, {}", self.name, self.country),
            _ => self.name.to_string(),
        }
    }
}

struct Database {
    cities: Vec<City>,
    /// Lower-cased city names, parallel to `cities`, for case-insensitive match.
    name_lower: Vec<String>,
    /// Lower-cased ASCII names (empty when identical to the display name), so a
    /// query like "zurich" matches "Zürich".
    ascii_lower: Vec<String>,
}

static DB: OnceLock<Database> = OnceLock::new();

fn database() -> &'static Database {
    DB.get_or_init(|| {
        // Fields: name, asciiname, region, country, lat, lon, timezone, population.
        // Rows are pre-sorted by descending population. Stored gzip-compressed;
        // decompress once and leak the buffer so the parsed slices can be
        // `&'static` (the database lives for the whole process anyway).
        let compressed: &'static [u8] = include_bytes!("../data/cities.tsv.gz");
        let mut decompressed = String::new();
        GzDecoder::new(compressed)
            .read_to_string(&mut decompressed)
            .expect("embedded city dataset is valid gzip");
        let raw: &'static str = Box::leak(decompressed.into_boxed_str());

        let mut cities = Vec::new();
        let mut name_lower = Vec::new();
        let mut ascii_lower = Vec::new();

        for line in raw.lines() {
            if line.is_empty() {
                continue;
            }
            let mut f = line.split('\t');
            let name = f.next().unwrap_or("");
            let ascii = f.next().unwrap_or("");
            let region = f.next().unwrap_or("");
            let country = f.next().unwrap_or("");
            let latitude = f.next().unwrap_or("").parse().unwrap_or(0.0);
            let longitude = f.next().unwrap_or("").parse().unwrap_or(0.0);
            let timezone = f.next().unwrap_or("");
            let population = f.next().unwrap_or("").parse().unwrap_or(0);
            if name.is_empty() || timezone.is_empty() {
                continue;
            }

            cities.push(City {
                name,
                region,
                country,
                latitude,
                longitude,
                timezone,
                population,
            });
            name_lower.push(name.to_lowercase());
            ascii_lower.push(if ascii.is_empty() {
                String::new()
            } else {
                ascii.to_lowercase()
            });
        }

        Database {
            cities,
            name_lower,
            ascii_lower,
        }
    })
}

/// Match quality, lower is better: 0 exact, 1 prefix, 2 substring, `None` if no
/// match. The best score across the display and ASCII names is used.
fn match_score(name_lower: &str, ascii_lower: &str, query: &str) -> Option<u8> {
    fn score(haystack: &str, q: &str) -> Option<u8> {
        if haystack == q {
            Some(0)
        } else if haystack.starts_with(q) {
            Some(1)
        } else if haystack.contains(q) {
            Some(2)
        } else {
            None
        }
    }
    let a = score(name_lower, query);
    let b = if ascii_lower.is_empty() {
        None
    } else {
        score(ascii_lower, query)
    };
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (Some(x), None) | (None, Some(x)) => Some(x),
        (None, None) => None,
    }
}

/// Search for cities matching `query`, returning up to `limit` results ranked
/// by match quality then population. Case- and diacritic-insensitive; an empty
/// query returns no results.
pub fn search(query: &str, limit: usize) -> Vec<City> {
    let q = query.trim().to_lowercase();
    if q.is_empty() || limit == 0 {
        return Vec::new();
    }
    let db = database();

    let mut matches: Vec<(u8, u32, usize)> = Vec::new();
    for (i, city) in db.cities.iter().enumerate() {
        if let Some(s) = match_score(&db.name_lower[i], &db.ascii_lower[i], &q) {
            matches.push((s, city.population, i));
        }
    }
    // Best score first; within a score, most populous first.
    matches.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    matches
        .into_iter()
        .take(limit)
        .map(|(_, _, i)| db.cities[i])
        .collect()
}

/// Number of cities in the embedded dataset.
pub fn city_count() -> usize {
    database().cities.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dataset_loads() {
        assert!(city_count() > 200_000, "got {}", city_count());
    }

    #[test]
    fn empty_query_returns_nothing() {
        assert!(search("", 5).is_empty());
        assert!(search("   ", 5).is_empty());
    }

    #[test]
    fn finds_major_cities_with_timezone() {
        let tokyo = &search("tokyo", 5)[0];
        assert_eq!(tokyo.name, "Tokyo");
        assert_eq!(tokyo.timezone, "Asia/Tokyo");
        assert_eq!(tokyo.country, "Japan");

        let london = search("london", 10);
        assert!(london.iter().any(|c| c.timezone == "Europe/London"));
    }

    #[test]
    fn resolves_indian_capital_coordinates() {
        // Selecting Delhi should fill Asia/Kolkata and plausible coordinates.
        let hit = &search("delhi", 5)[0];
        assert_eq!(hit.timezone, "Asia/Kolkata");
        assert!((28.0..29.5).contains(&hit.latitude));
        assert!((76.5..78.0).contains(&hit.longitude));
    }

    #[test]
    fn exact_match_outranks_substring() {
        // "York" (exact) should come before "New York" (substring) for "york".
        let hits = search("york", 10);
        assert_eq!(hits[0].name.to_lowercase(), "york");
    }

    #[test]
    fn limit_is_respected() {
        assert!(search("san", 3).len() <= 3);
    }

    #[test]
    fn label_formats_parts() {
        let c = City {
            name: "Pune",
            region: "Maharashtra",
            country: "India",
            latitude: 18.5,
            longitude: 73.9,
            timezone: "Asia/Kolkata",
            population: 100,
        };
        assert_eq!(c.label(), "Pune, Maharashtra, India");
    }
}
