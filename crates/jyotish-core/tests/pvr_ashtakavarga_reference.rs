//! Additional worked ashtakavarga examples as transcribed by PyJHora's
//! `pvr_tests.py`, chapter 12, exercises 18–21 and examples 40–42:
//! https://github.com/naturalstupid/PyJHora/blob/main/src/jhora/tests/pvr_tests.py
//! Values are static published examples, not generated from this implementation.
use jyotish_core::{ashtakavarga, ashtakavarga::ashtakavarga_reductions, Rashi};

#[test]
fn pvr_chart_six_bav_and_sav() {
    use Rashi::*;
    // Chart 6: Su/Ma/Me Gemini, Mo Pisces, Ju/Sa Leo, Ve Aries, Asc Virgo.
    let av = ashtakavarga([Mithuna, Meena, Mithuna, Mithuna, Simha, Mesha, Simha, Kanya]);
    assert_eq!(av.bav, [
        [5,3,5,3,4,4,2,3,5,4,5,5], [3,2,5,3,6,3,4,5,5,5,3,5],
        [4,3,4,3,4,3,2,5,1,3,3,4], [7,4,7,4,4,3,4,4,4,3,6,4],
        [4,3,5,6,3,7,4,3,5,6,5,5], [8,7,4,3,3,2,4,6,4,4,4,3],
        [3,3,4,3,2,3,2,3,4,5,3,4], [5,5,6,3,6,3,1,7,3,4,3,3],
    ]);
    assert_eq!(av.sav, [34,25,34,25,26,25,22,29,28,30,29,30]);
}

#[test]
fn pvr_chart_twelve_sav() {
    use Rashi::*;
    let av = ashtakavarga([Dhanu, Makara, Vrishchika, Dhanu, Vrishchika, Vrishabha, Meena, Kanya]);
    assert_eq!(av.sav, [24,25,31,28,27,39,33,29,26,22,28,25]);
}

#[test]
fn pvr_chart_eleven_mercury_reductions_and_pindas() {
    use Rashi::*;
    let mut av = ashtakavarga([Mithuna, Meena, Mithuna, Mithuna, Simha, Mesha, Simha, Mesha]);
    av.bav = [[7,4,7,4,4,3,4,4,4,3,6,4]; 8];
    let positions = [Mithuna, Meena, Mithuna, Mithuna, Simha, Mesha, Simha, Tula, Mesha, Mesha];
    let result = ashtakavarga_reductions(&av, positions, 5);
    assert_eq!(result.trikona[3], [3,1,3,0,0,0,0,0,0,0,2,0]);
    assert_eq!((result.rasi_pinda[3], result.graha_pinda[3], result.sodhya_pinda[3]), (77, 75, 152));
}
