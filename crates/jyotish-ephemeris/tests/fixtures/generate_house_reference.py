"""Generate static wrapper cross-checks, NOT an independent ephemeris.

Requires pyswisseph 2.10.3.2 (Swiss Ephemeris 2.10.03). This script is not
needed to run the tests. From the repository root:
    python crates/jyotish-ephemeris/tests/fixtures/generate_house_reference.py

Both the Python reference and Rust production wrapper call Swiss Ephemeris;
these cases detect wiring, zodiac, location and cusp-order regressions but do
not independently verify the astronomical algorithm.
"""
import csv
from pathlib import Path
import swisseph as swe

if swe.version != "2.10.03":
    raise RuntimeError(f"Expected Swiss Ephemeris 2.10.03, got {swe.version}")

cases = [
    ("London_1900", 2415020.5, 51.5074, -0.1278),
    ("Sydney_1950", 2433282.5, -33.8688, 151.2093),
    ("SanFrancisco_2000", 2451544.5, 37.7749, -122.4194),
    ("Delhi_2024", 2460409.25, 28.6139, 77.2090),
]
systems = [("placidus", b"P"), ("koch", b"K"), ("porphyry", b"O"),
           ("regiomontanus", b"R"), ("campanus", b"C"), ("equal", b"A"),
           ("whole", b"W"), ("alcabitius", b"B"), ("morinus", b"M"),
           ("topocentric", b"T"), ("vehlow", b"V")]
zodiacs = [("Tropical", None), ("Lahiri", swe.SIDM_LAHIRI),
           ("PushyaPaksha", swe.SIDM_TRUE_PUSHYA), ("Krishnamurti", swe.SIDM_KRISHNAMURTI)]
out = Path(__file__).with_name("pyswisseph_houses_2_10_03.csv")
with out.open("w", newline="", encoding="utf-8") as stream:
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(["case", "jd_ut", "latitude", "longitude", "zodiac", "system"] +
                    [f"cusp{i}" for i in range(1, 13)] + ["asc", "mc", "armc", "vertex"])
    for label, jd, lat, lon in cases:
        for zodiac, sidereal_mode in zodiacs:
            flags = 0
            if sidereal_mode is not None:
                swe.set_sid_mode(sidereal_mode)
                flags = swe.FLG_SIDEREAL
            for name, code in systems:
                cusps, angles = swe.houses_ex(jd, lat, lon, code, flags)
                writer.writerow([label, jd, lat, lon, zodiac, name] +
                                [f"{v:.10f}" for v in (*cusps, *angles[:4])])
print(f"Wrote {out}")
