//! PVR Narasimha Rao's worked examples from "Unified Nakshatra Dasa Approach"
//! (2014): each chart as printed in the paper (lagna, then Su Mo Ma Me Ju Ve
//! Sa Ra Ke), with the dasha and seed Rao chose. The assessment must agree
//! with him, apart from the listed exceptions, which say why it doesn't.

use jyotish_core::conditional::{assess, ChartPoints, HouseRule, SeedPoint};

struct Example {
    n: u32,
    chart: &'static str,
    lagna: &'static str,
    grahas: [&'static str; 9],
    retro: &'static [&'static str],
    dasha: &'static str,
    seed: &'static str,
}

#[rustfmt::skip]
const EXAMPLES: &[Example] = &[
    Example {
        n: 1,
        chart: "D-7 Annual TP 1995-96",
        lagna: "18 Ta 49",
        grahas: ["12 Ge 16", "11 Cn 44", "5 Vi 36", "29 Vi 54", "21 Sg 02", "29 Pi 46", "26 Cn 09", "1 Cp 50", "1 Cn 50"],
        retro: &[],
        dasha: "Shodasottari",
        seed: "Moon",
    },
    Example {
        n: 2,
        chart: "D-7 Annual TP 1998-99",
        lagna: "18 Li 34",
        grahas: ["29 Ge 02", "24 Ge 58", "11 Ar 06", "9 Pi 06", "14 Ge 46", "24 Cp 22", "11 Pi 10", "4 Sg 09", "4 Ge 09"],
        retro: &[],
        dasha: "Vimshottari",
        seed: "Lagna",
    },
    Example {
        n: 3,
        chart: "D-24 Annual TP 1987-88",
        lagna: "16 Ta 30",
        grahas: ["22 Le 59", "12 Cp 09", "24 Ge 28", "0 Vi 58", "6 Vi 31", "3 Cp 48", "3 Vi 20", "24 Ar 52", "24 Ar 52"],
        retro: &[],
        dasha: "Shatabdika",
        seed: "Moon",
    },
    Example {
        n: 4,
        chart: "D-4 Annual TP 1994-95",
        lagna: "21 Pi 31",
        grahas: ["14 Sg 59", "15 Pi 51", "11 Pi 28", "24 Pi 45", "18 Ar 53", "4 Li 46", "2 Le 06", "6 Sc 22", "6 Ta 22"],
        retro: &["Ju"],
        dasha: "Vimshottari",
        seed: "Moon",
    },
    Example {
        n: 5,
        chart: "D-7 Annual TP 2000-01",
        lagna: "25 Li 01",
        grahas: ["2 Sc 20", "5 Ta 26", "27 Sg 21", "9 Sc 50", "2 Vi 03", "2 Le 37", "15 Li 10", "16 Cp 47", "16 Cn 47"],
        retro: &[],
        dasha: "Vimshottari",
        seed: "Lagna",
    },
    Example {
        n: 6,
        chart: "D-7 Annual TP 2002-03",
        lagna: "4 Ta 51",
        grahas: ["9 Vi 10", "17 Cn 44", "26 Le 53", "9 Vi 17", "3 Sg 25", "23 Aq 16", "18 Ge 04", "14 Ge 21", "14 Sg 21"],
        retro: &[],
        dasha: "Shodasottari",
        seed: "Moon",
    },
    Example {
        n: 7,
        chart: "D-7 Annual TP 1999-2000",
        lagna: "6 Ge 40",
        grahas: ["15 Vi 20", "27 Sg 03", "7 Cp 13", "19 Aq 52", "29 Ta 21", "27 Li 28", "9 Vi 22", "29 Vi 15", "29 Pi 15"],
        retro: &["Ju", "Sa"],
        dasha: "Vimshottari",
        seed: "Moon",
    },
    Example {
        n: 8,
        chart: "D-7 Annual TP 2002-03",
        lagna: "20 Pi 32",
        grahas: ["11 Li 09", "22 Cp 51", "3 Pi 13", "13 Aq 24", "4 Vi 01", "9 Pi 57", "14 Cn 18", "29 Cn 07", "29 Cp 07"],
        retro: &[],
        dasha: "Dwisaptati Sama",
        seed: "Moon",
    },
    Example {
        n: 9,
        chart: "D-10 Annual TP 2008-09",
        lagna: "29 Pi 44",
        grahas: ["1 Le 38", "3 Vi 34", "17 Pi 09", "0 Vi 07", "13 Cn 54", "19 Pi 11", "23 Sg 40", "12 Vi 16", "12 Pi 16"],
        retro: &["Ju"],
        dasha: "Shatabdika",
        seed: "Sun",
    },
    Example {
        n: 10,
        chart: "D-10 Annual TP 2012-13",
        lagna: "1 Cp 54",
        grahas: ["10 Pi 55", "8 Li 59", "28 Vi 03", "15 Ta 22", "11 Ta 37", "23 Pi 42", "1 Li 12", "7 Sg 34", "7 Ge 34"],
        retro: &[],
        dasha: "Shattrimsa Sama",
        seed: "Moon",
    },
    Example {
        n: 11,
        chart: "D-10 Annual TP 2000-01",
        lagna: "3 Aq 40",
        grahas: ["1 Aq 40", "29 Ar 09", "10 Cp 51", "25 Sg 49", "29 Ge 55", "13 Sc 08", "12 Le 48", "10 Sc 37", "10 Ta 37"],
        retro: &["Me"],
        dasha: "Ashtottari",
        seed: "Moon",
    },
    Example {
        n: 12,
        chart: "D-10 Annual TP 2004-05",
        lagna: "6 Ge 30",
        grahas: ["29 Vi 54", "0 Vi 55", "4 Vi 05", "25 Sg 31", "18 Aq 53", "8 Ar 32", "14 Cp 12", "18 Vi 16", "18 Pi 16"],
        retro: &["Ve"],
        dasha: "Vimshottari",
        seed: "Lagna",
    },
    Example {
        n: 13,
        chart: "D-12 Annual TP 1956-57",
        lagna: "15 Sg 06",
        grahas: ["12 Ar 15", "22 Li 15", "29 Sg 19", "27 Pi 27", "2 Ar 30", "2 Vi 49", "1 Cp 37", "3 Pi 58", "3 Vi 58"],
        retro: &["Ma"],
        dasha: "Vimshottari",
        seed: "Moon",
    },
    Example {
        n: 14,
        chart: "D-12 Annual TP 1984-85",
        lagna: "22 Ge 38",
        grahas: ["25 Sg 29", "5 Ge 28", "5 Ar 35", "14 Cp 49", "7 Ar 34", "24 Vi 12", "15 Ta 57", "20 Le 14", "20 Aq 14"],
        retro: &["Me", "Ju"],
        dasha: "Vimshottari",
        seed: "Moon",
    },
    Example {
        n: 15,
        chart: "D-10 Annual TP 1984-85",
        lagna: "16 Le 09",
        grahas: ["1 Sg 14", "14 Ar 33", "20 Sc 21", "17 Sg 21", "16 Pi 18", "9 Cp 50", "8 Ar 18", "28 Ge 08", "28 Sg 08"],
        retro: &["Me", "Ju"],
        dasha: "Vimshottari",
        seed: "Moon",
    },
    Example {
        n: 16,
        chart: "Navamsa (D-9) Annual TP 2000-01",
        lagna: "29 Ar 33",
        grahas: ["13 Ar 46", "27 Vi 49", "2 Ar 21", "20 Ar 21", "16 Pi 05", "14 Ge 35", "9 Aq 59", "17 Cn 16", "17 Cp 16"],
        retro: &["Me"],
        dasha: "Ashtottari",
        seed: "Moon",
    },
    Example {
        n: 17,
        chart: "Navamsa (D-9) Annual TP 1992-93",
        lagna: "23 Le 00",
        grahas: ["24 Vi 14", "1 Cp 30", "23 Aq 20", "5 Aq 48", "10 Li 11", "5 Cp 49", "1 Le 42", "9 Ge 02", "9 Sg 02"],
        retro: &["Me", "Sa"],
        dasha: "Vimshottari",
        seed: "Moon",
    },
    Example {
        n: 18,
        chart: "D-16 Annual TP 1996-97",
        lagna: "29 Li 23",
        grahas: ["13 Cp 30", "19 Aq 55", "28 Aq 22", "9 Vi 26", "15 Sc 43", "21 Aq 51", "13 Cp 06", "27 Aq 40", "27 Aq 40"],
        retro: &[],
        dasha: "Shattrimsa Sama",
        seed: "Moon",
    },
    Example {
        n: 19,
        chart: "D-10 Natal (George W Bush)",
        lagna: "29 Ge 37",
        grahas: ["8 Cp 09", "22 Ta 41", "23 Cp 26", "1 Ge 24", "8 Ta 14", "4 Aq 41", "14 Li 35", "13 Sg 50", "13 Ge 50"],
        retro: &[],
        dasha: "Ashtottari",
        seed: "Moon",
    },
    Example {
        n: 20,
        chart: "D-10 Natal (John F Kennedy)",
        lagna: "17 Ar 40",
        grahas: ["17 Ar 14", "16 Ar 17", "28 Sg 41", "20 Cp 13", "15 Vi 10", "18 Cp 09", "4 Li 03", "16 Ge 44", "16 Sg 44"],
        retro: &[],
        dasha: "Ashtottari",
        seed: "Lagna",
    },
    Example {
        n: 21,
        chart: "D-7 Natal Chart (1971-03-31)",
        lagna: "22 Cn 38",
        grahas: ["28 Ta 57", "18 Le 32", "11 Ar 24", "12 Ta 20", "21 Aq 41", "5 Ar 23", "14 Li 33", "1 Aq 17", "1 Le 17"],
        retro: &["Ju"],
        dasha: "Chaturashiti Sama",
        seed: "Moon",
    },
    Example {
        n: 22,
        chart: "D-7 Natal Chart (1970-04-04)",
        lagna: "7 Sg 12",
        grahas: ["25 Ar 54", "28 Le 05", "14 Li 42", "29 Ar 52", "16 Sg 18", "3 Ge 23", "23 Cn 41", "14 Ge 55", "14 Sg 55"],
        retro: &["Ju"],
        dasha: "Vimshottari",
        seed: "Lagna",
    },
    Example {
        n: 24,
        chart: "D-24 Natal Chart (1970-04-04)",
        lagna: "3 Cn 16",
        grahas: ["11 Aq 41", "23 Cn 27", "7 Ge 32", "12 Sc 25", "21 Ar 35", "7 Pi 19", "29 Le 45", "12 Sc 34", "12 Sc 34"],
        retro: &["Ju"],
        dasha: "Vimshottari",
        seed: "Moon",
    },
    Example {
        n: 25,
        chart: "D-4 Natal Chart (1970-04-04)",
        lagna: "4 Pi 27",
        grahas: ["28 Vi 03", "28 Sc 54", "21 Cp 15", "17 Ar 04", "13 Cp 36", "6 Cn 13", "4 Li 57", "17 Le 06", "17 Aq 06"],
        retro: &["Ju"],
        dasha: "Vimshottari",
        seed: "Lagna",
    },
    Example {
        n: 26,
        chart: "D-4 Natal Chart (1976-04-25)",
        lagna: "21 Ta 08",
        grahas: ["19 Cn 38", "1 Sc 56", "13 Pi 27", "9 Ta 35", "28 Cn 16", "21 Sg 46", "17 Cn 23", "20 Ar 41", "20 Li 41"],
        retro: &[],
        dasha: "Vimshottari",
        seed: "Lagna",
    },
    Example {
        n: 27,
        chart: "D-4 Natal Chart (1975-07-13)",
        lagna: "26 Ta 31",
        grahas: ["22 Pi 12", "15 Ta 06", "5 Li 01", "6 Vi 56", "2 Ar 37", "11 Sc 37", "29 Pi 22", "28 Sc 58", "28 Ta 58"],
        retro: &[],
        dasha: "Shattrimsa Sama",
        seed: "Moon",
    },
    Example {
        n: 28,
        chart: "Navamsa (D-9) Natal Chart (1975-07-13)",
        lagna: "14 Cp 41",
        grahas: ["12 Ge 26", "26 Sc 29", "26 Le 17", "23 Sg 06", "5 Ar 54", "3 Cn 37", "28 Ge 36", "5 Vi 10", "5 Pi 10"],
        retro: &[],
        dasha: "Vimshottari",
        seed: "Moon",
    },
    Example {
        n: 29,
        chart: "Navamsa (D-9) Natal Chart (1970-04-04)",
        lagna: "25 Ta 02",
        grahas: ["18 Cp 07", "27 Ge 33", "10 Sg 20", "8 Ta 24", "8 Cp 06", "21 Ge 29", "26 Le 09", "23 Pi 28", "23 Vi 28"],
        retro: &["Ju"],
        dasha: "Ashtottari",
        seed: "Moon",
    },
    Example {
        n: 31,
        chart: "D-10 Natal Chart (Swami Sivananda, 1887-09-08)",
        lagna: "6 Aq 09",
        grahas: ["28 Pi 12", "28 Sc 42", "16 Ge 20", "2 Pi 20", "4 Aq 37", "9 Vi 59", "8 Le 20", "24 Aq 51", "24 Le 51"],
        retro: &["Ve"],
        dasha: "Dwisaptati Sama",
        seed: "Lagna",
    },
    Example {
        n: 32,
        chart: "D-10 Natal Chart (Swami Vivekananda, 1863-01-12)",
        lagna: "29 Le 59",
        grahas: ["24 Ta 21", "24 Cn 13", "14 Ge 38", "20 Cp 47", "21 Sc 32", "7 Pi 29", "2 Vi 54", "23 Cn 33", "23 Cp 33"],
        retro: &[],
        dasha: "Panchottari",
        seed: "Lagna",
    },
];

/// Examples where the dasha differs from Rao's, and why.
const DASHA_EXCEPTIONS: &[(u32, &str)] = &[
    (4, "Jupiter lands exactly on the threshold; Rao calls him not particularly strong"),
    (5, "Ketu scores as in a friend's sign; Rao has him in a neutral one"),
    (8, "Rahu at 29° Cancer takes the sign-edge penalty, which Rao ignores; and Jupiter is 1.5° short of the 7th bhava"),
    // Pushkara strength is our addition; Rao's paper doesn't score it.
    (6, "Pushkara: deeply combust Mercury at 9°17' Virgo gains from its Pushkara navamsa and overtakes Jupiter"),
    (29, "Pushkara: Mercury at 8°24' Taurus gains from its Pushkara navamsa and overtakes Mars"),
    // Association with the 1st and 5th lords is also our addition.
    (15, "1st lord: retrograde Mercury conjunct the lagna lord Sun reaches the threshold; Rao calls him not strong"),
];

/// Examples where the seed differs from Rao's, and why.
const SEED_EXCEPTIONS: &[(u32, &str)] = &[
    (2, "Pushkara: the dark Moon at 24°58' Gemini gains from its Pushkara navamsa and edges past the lagna"),
    (5, "Rao drops the Moon for marana karaka sthana alone; the Moon's other strengths outweigh it here"),
    (8, "a node 6° away costs the Moon more than Rao counts"),
    (11, "the Moon is within 1° of the sign's edge, which Rao lets pass here but not in Example 12"),
    (22, "Rao drops the Moon for empty kendras alone"),
    (32, "Rao drops the Moon for Rahu within a degree alone"),
];

fn at(s: &str) -> f64 {
    let p: Vec<&str> = s.split_whitespace().collect();
    let sign = ["Ar", "Ta", "Ge", "Cn", "Le", "Vi", "Li", "Sc", "Sg", "Cp", "Aq", "Pi"]
        .iter()
        .position(|&x| x == p[1])
        .unwrap();
    sign as f64 * 30.0 + p[0].parse::<f64>().unwrap() + p[2].parse::<f64>().unwrap() / 60.0
}

#[test]
fn rao_examples_pick_raos_dasha_and_seed() {
    let names = ["Su", "Mo", "Ma", "Me", "Ju", "Ve", "Sa", "Ra", "Ke"];
    let mut wrong = Vec::new();
    for e in EXAMPLES {
        let mut retrograde = [false; 9];
        for r in e.retro {
            retrograde[names.iter().position(|n| n == r).unwrap()] = true;
        }
        let p = ChartPoints {
            lagna: at(e.lagna),
            grahas: e.grahas.map(at),
            retrograde,
            chalit: None,
            pushkara_patel: false,
        };
        let a = assess(&p, HouseRule::Rao);
        let seed = match a.recommended_seed {
            SeedPoint::Moon => "Moon",
            SeedPoint::Lagna => "Lagna",
            SeedPoint::Sun => "Sun",
        };
        let dasha_ok = a.recommended.name == e.dasha;
        let seed_ok = seed == e.seed;
        let dasha_exc = DASHA_EXCEPTIONS.iter().any(|x| x.0 == e.n);
        let seed_exc = SEED_EXCEPTIONS.iter().any(|x| x.0 == e.n);
        if dasha_ok == dasha_exc {
            wrong.push(format!(
                "Example {} ({}): dasha {}, Rao {}{}",
                e.n,
                e.chart,
                a.recommended.name,
                e.dasha,
                if dasha_exc { " (listed as an exception but now agrees)" } else { "" }
            ));
        }
        if seed_ok == seed_exc {
            wrong.push(format!(
                "Example {} ({}): seed {seed}, Rao {}{}",
                e.n,
                e.chart,
                e.seed,
                if seed_exc { " (listed as an exception but now agrees)" } else { "" }
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
