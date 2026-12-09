//! Bhava arudhas (A1 = Arudha Lagna … A12 = Upapada) for a cast chart.

use jyotish_core::{bhava_arudhas as core_bhava_arudhas, Rashi};

use crate::Chart;

/// The twelve bhava arudhas from the chart's D1 placements.
pub fn bhava_arudhas(chart: &Chart) -> [Rashi; 12] {
    let mut signs = [0usize; 9];
    let mut degrees = [0.0f64; 9];
    for p in &chart.grahas {
        let i = p.graha as usize;
        signs[i] = p.rashi.index();
        degrees[i] = p.degrees_in_rashi();
    }
    core_bhava_arudhas(chart.lagna.rashi, &signs, &degrees)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cast_chart, BirthData, Zone, SIDEREAL_TEST_LOCK};
    use jyotish_core::Ayanamsa;
    use jyotish_ephemeris::{NodeModel, Settings, Source};

    /// PyJHora's arudha self-test chart: Chennai, 1996-12-07 10:34:00, +5:30,
    /// True Pushya ayanamsa. Expected A1..A12 signs from JHora.
    #[test]
    fn chennai_bhava_arudhas_match_jhora() {
        let _g = SIDEREAL_TEST_LOCK.lock().unwrap();
        let bd = BirthData {
            year: 1996,
            month: 12,
            day: 7,
            hour: 10,
            minute: 34,
            second: 0,
            zone: Zone::FixedMinutes(330),
            latitude: 13.0878,
            longitude: 80.2785,
        };
        let settings = Settings {
            ayanamsa: Ayanamsa::PushyaPaksha,
            nakshatra_ayanamsa: None,
            node: NodeModel::Mean,
            source: Source::Moshier,
            ..Settings::default()
        };
        let chart = cast_chart(&bd, settings).unwrap();
        let got = bhava_arudhas(&chart);
        use Rashi::*;
        // JHora's sign-level A1..A12 (via PyJHora on these placements). A11 is
        // Scorpio-ruled and resolves to Ketu's sign (Cancer) via the Jaimini
        // stronger-co-lord rule.
        let jhora = [
            Vrishabha, Mesha, Mithuna, Dhanu, Meena, Meena, // A1..A6
            Tula, Vrishchika, Dhanu, Karka, Karka, Kanya, // A7..A12
        ];
        assert_eq!(got, jhora);
    }
}
