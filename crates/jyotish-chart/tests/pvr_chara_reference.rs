//! PyJHora `pvr_tests.py`, `chara_dhasa_test`, KN Rao method, Chennai.
//! https://github.com/naturalstupid/PyJHora/blob/main/src/jhora/tests/pvr_tests.py
//! This checks the published sign/duration sequence, not its timestamp rules
//! or the unrelated Chara variants in that source.
use jyotish_chart::{cast_chart, BirthData, Zone};
use jyotish_core::{chara, Ayanamsa, Rashi};
use jyotish_ephemeris::{NodeModel, Settings, Source};

#[test]
fn chennai_kn_rao_chara_dasha_matches_published_sequence() {
    let birth = BirthData { year: 1996, month: 12, day: 7, hour: 10, minute: 34, second: 0,
        zone: Zone::FixedMinutes(330), latitude: 13.0878, longitude: 80.2785 };
    let settings = Settings { ayanamsa: Ayanamsa::Lahiri, node: NodeModel::Mean,
        source: Source::Moshier, nakshatra_ayanamsa: None };
    let chart = cast_chart(&birth, settings).unwrap();
    let mut signs = [0; 9];
    let mut degrees = [0.0; 9];
    for planet in &chart.grahas {
        signs[planet.graha as usize] = planet.rashi.index();
        degrees[planet.graha as usize] = planet.longitude.rem_euclid(30.0);
    }
    let dasha = chara(&signs, &degrees, chart.lagna.rashi.index());
    use Rashi::*;
    let expected = [(Makara,10.), (Dhanu,12.), (Vrishchika,4.), (Tula,12.), (Kanya,9.), (Simha,9.),
        (Karka,9.), (Mithuna,6.), (Vrishabha,5.), (Mesha,4.), (Meena,3.), (Kumbha,11.)];
    assert_eq!(dasha.len(), expected.len());
    for (period, (rashi, years)) in dasha.iter().zip(expected) {
        assert_eq!((period.sign, period.years), (rashi, years));
    }
}
