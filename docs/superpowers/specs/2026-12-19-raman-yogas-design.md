# Raman's Three Hundred Important Combinations — design

## Intent

Add the yogas B.V. Raman lists in *Three Hundred Important Combinations* to the yoga card,
beside the JHora catalogue the app already reproduces, and let both be read in any divisional
chart. Record the native's sex on a chart so Raman's sex-specific yogas can be judged.

## Decisions (the user's)

- **Append, don't replace.** Raman's yogas are added; JHora's stay as they are. Where a yoga
  is in both catalogues and the definitions differ, the user decides each case. Until then the
  JHora version stands and the Raman one is not added.
- **"Powerful", "strong", "strongly disposed"** use JHora's strong test already in
  `yogas.rs`: in a kendra or kona, own or exaltation sign, or a friend's sign.
- **Separate module** (`crates/jyotish-core/src/raman.rs`, split by topic if it grows) reusing
  `yogas.rs`'s helpers, with Raman's name, definition, results and forming planets per yoga.
- **Sex** is recorded on charts (male / female / unrecorded). Sex-specific yogas use it; with no
  sex recorded they are judged both ways and labelled "for a man" / "for a woman".
- **Divisional charts**: the yoga card gets a varga picker (like the Pushkara card). The
  chosen varga's signs stand in for the rasi chart's in every check, JHora's and Raman's.

## Shape

- `YogaChart` gains what Raman's tests need that it lacks: sex, day or night birth, the Moon's
  phase (waxing, full), Gulika/Mandi signs, Vaiseshikamsa counts, D60 (shashtiamsa) names,
  combustion, digbala, longitudes for degree tests (deep exaltation, "10th degree of Libra").
- Groups follow Raman's topics: Lunar/Solar/Mahapurusha-type (Part I), Nabhasa, Body,
  Dhana, Daridra, Speech, Siblings, House and mother, Children, Spouse, Fortune, Raja, Arishta
  and disease, Raja yoga bhanga. Each row is tagged as Raman's so the card can filter by source.
- Results text is Raman's, lightly cleaned of OCR errors; no rewording.

## Non-goals

- Raman's ±1 unit yoga-strength scoring (not requested now).
- Casting his example charts as tests (not requested now); tests use constructed charts.
- Changing any JHora yoga without a ruling.

## Left to the builder

- Terms the book uses without defining (cruel / benefic navamsa, "dry" planets and signs,
  Gopuramsa etc.) follow the standard Parasari definitions; each such call is noted in a doc
  comment on the check that makes it.
- Order of delivery: infrastructure (sex, varga picker, module) first, then yogas topic by
  topic in reviewable PRs.
