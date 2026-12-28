# Changelog

What changed in each release of the jyotish-rs app. Every release needs a section here,
`## [x.y.z] - YYYY-MM-DD`, written for people who use the app. The release workflow publishes
the section as the release notes and in the in-app update, and refuses to release a version
without one.

## [1.7.0] - 2026-12-28

### Added
- **Yogas by rasi, bhava chalit or both:** a new choice on the Yogas card, for JHora's and Raman's
  yogas in any divisional chart. Every yoga is tagged Rasi, Chalit or Rasi + Chalit.
  - In the chalit, a planet's house is its bhava, planets are conjunct when they share a bhava, and
    houses from the Moon or another planet are counted by degree.
  - Dignity, lordship, exchanges and aspects go by sign in both.
  - The card now shows both by default. Choose "Rasi only" for the yogas as they were before.

### Fixed
- **Conditional dashas, dasha seed:**
  - Rahu and Ketu no longer count as support for the lagna or the Sun, matching the Moon.
  - Neecha Bhanga Raja Yoga now fully cancels a deeply debilitated Moon's penalty, and the factor
    says what cancels it.

## [1.6.3] - 2026-12-25

### Changed
- A fresh build of 1.6.2, with no changes to the app. Updating is optional.

## [1.6.2] - 2026-12-25

### Fixed
- **Conditional dashas, Neecha Bhanga Raja Yoga:** more ways to qualify. Besides the lord of the
  debilitated planet's sign, or the planet exalted there, in a kendra from the lagna or the Moon,
  debilitation is now also cancelled by:
  - the lord of the planet's exaltation sign in such a kendra;
  - the planet exalted in its sign conjunct it.
- When the Moon is the cancelling planet it now counts only from the lagna. Before, it was always
  "in a kendra from the Moon", which cancelled every debilitated Jupiter, and Mars in Cancer.
- The strength factor now says why the debilitation is cancelled.

## [1.6.1] - 2026-12-25

### Changed
- **Conditional dashas, controlling-planet strength:**
  - A debilitated planet now scores −6, mirroring exaltation's +6.
  - With Neecha Bhanga Raja Yoga (the lord of its sign, or the planet exalted there, in a kendra
    from the lagna or the Moon), debilitation instead counts as +2.
  - Conjunction, exchange or a strong aspect with the 1st or 5th lord now adds strength, the
    same way the 9th and 10th lords do.
  - Pushkara counts for less: bhaga +3, Pushkara vargottama +2, Pushkara navamsa +1.
- **Conditional dashas, dasha seed:** the Moon, lagna and Sun checks (planets in kendras from the
  Moon, kendras and trikonas from the lagna, trines from the Sun, and the Moon's neecha bhanga)
  now follow the panel's House rule instead of counting by sign only.
- The conditional dashas panel now reminds you that its strength scores are automated, and that
  your own judgement of the chart should have the final say.

### Fixed
- Rahu and Ketu no longer count as planets in kendras from the Moon, so they no longer
  strengthen the Moon as the dasha seed.

## [1.6.0] - 2026-12-22

### Added
- **Themes** (View → Theme): recolour the whole app. **System** keeps today's look and follows
  your Mac's or PC's light or dark setting. The others are **Parchment** (cream and gold),
  **Saffron** (ivory and saffron), **Lotus** (blush and rose), **Midnight** (navy and gold),
  **Tulsi** (forest green and brass) and **Eclipse** (charcoal and copper). Each has a matching
  chart palette.
- Chart Theme has a new **Match Theme** option, so the charts follow the app theme. Choosing a
  theme switches the charts back to matching; picking a chart theme of your own still overrides
  it.

### Changed
- Open charts appear as browser-style tabs, each with a small chart icon.
- Dropdowns have a cleaner, modern look.
- On chart cards the varga picker is left-aligned, and **Rasi** and **AP** form one toggle group
  of the same height.

## [1.5.1] - 2026-12-22

### Changed
- The Deities card and Compare's deity metric now use the app's calculation engine, the same one
  behind the new jyotish-rs API. The deities themselves are unchanged.

## [1.5.0] - 2026-12-20

### Added
- **B.V. Raman's *Three Hundred Important Combinations*** on the Yoga card, beside the
  Jagannatha Hora yogas. Raman's yogas carry a "Raman #N" tag and his own description of
  the results. They cover wealth, poverty, speech, siblings, home and mother, children,
  marriage, fortune, Raja yogas (with Neechabhanga and Raja Yoga Bhanga) and Arishta yogas.
  Where Raman defines a yoga differently from Jagannatha Hora, both versions are shown and
  each is labelled.
- **Yogas in any divisional chart:** pick a varga on the Yoga card to check its yogas in that
  chart.
- **Source filter** on the Yoga card: show all yogas, only Jagannatha Hora's, or only Raman's.
- **Sex on charts:** the birth details now record sex (optional). Raman's yogas that differ
  for men and women use it. If it isn't recorded, both readings are shown.

## [1.4.1] - 2026-12-19

### Fixed
- The Transit chart card could freeze the app when it appeared before transit positions had
  loaded.

## [1.4.0] - 2026-12-19

### Added
- **Pushkara card:** every sign's Pushkara bhaga and two Pushkara navamsas in one table. Spots a
  planet or the lagna occupies are highlighted with the body and its degree, and the rest are
  greyed out. A Pushkara bhaga shows as a solid ◆ chip, a Pushkara navamsa that is also
  vargottama as an outlined ★ chip, and any other Pushkara navamsa as a soft tint. Pick a
  divisional chart at the top to read it in D9, D10 and so on. Add it from the card palette.
- **Pushkara in conditional dashas:** a dasha's controlling planet, and the Moon or Sun as its
  seed, now gains strength from Pushkara placements: +5 for a Pushkara bhaga, +4 for a Pushkara
  vargottama navamsa and +1.5 for any other Pushkara navamsa (only the strongest counts). A
  Pushkara vargottama planet in the first or last degrees of a sign no longer takes the
  sign-edge penalty. The Pushkara bhaga follows your table choice (Jataka Parijata or
  C.S. Patel) under Calculation settings → Bhagas.
- **Ayanamsas:** Rohini-Paksha, Jagannatha and Deva-datta, as in Jagannatha Hora.

## [1.3.2] - 2026-12-18

### Added
- **Starter charts:** a new install also gets Aakash (AC Astro) under **Astrologers**. Existing
  chart libraries are unchanged.

## [1.3.0] - 2026-12-17

### Added
- **Chart tabs:** every chart you open or cast gets its own tab above the Chart | Tithi
  Pravesha | … row. Click a tab to switch, **×** (or a middle-click) to close it, and **+** for a
  new chart. Each tab keeps its place as you left it: computed Tithi Pravesha, Tajaka and
  Progressions, the transit moment and rectification nudges. Opening a saved chart that is
  already open switches to its tab, and your open tabs come back the next time you launch.
  Unsaved charts show their title in italics.

## [1.2.0] - 2026-12-10

### Added
- **Prashna charts:** the New chart sheet has a **✦ Prashna — now** button. It fills in this
  moment at your Prashna place, names the chart and files it under **Prashna**; check the
  details and cast. The place you cast a Prashna for is remembered for next time (pick a city
  first to use somewhere else).
- **Shadbala charts:** the Shadbala card now opens as a chart (switch back with
  **Table | Chart**). Shadbala stacks the six balas for each planet with its total as a % of the
  required strength on top; Bhava bala stacks each house; Vimsopaka and Vaiseshikamsa compare
  the four schemes side by side.

### Removed
- The **List** dasha style (**View → Dasha Style**). Dasha cards always show the expandable tree.

### Fixed
- Opening a chart no longer briefly pairs it with the previous chart's transit moment.

## [1.1.0] - 2026-12-09

### Added
- **Starter charts:** a new install opens with five charts to explore: P.V.R. Narasimha Rao,
  K.N. Rao, Sanjay Rath and B.V. Raman under **Astrologers**, and the app's author under
  **Author**. If you already have charts, your library is left as it is.

## [1.0.0] - 2026-12-08

### Added
- **Dasha list view:** **View → Dasha Style → List** shows dasha cards as JHora-style rows
  instead of the tree. Each period at the chosen depth is shown as its chain of lords
  (**Me-Ma-Sa**) in planet colours, with its weekday and start date. **− / +** change the depth,
  **↑ / ↓** page through time, the scroll wheel steps a row, and **Now** returns to the running
  period. Rasi dashas show their signs in element colours.
- **Julian calendar:** the birth sheet has a **Calendar** choice (Gregorian or Julian) for dates
  before 1582, and later where the switch came later (Britain 1752, Russia 1918). A Julian chart
  also shows its dasha dates, annual-chart moments and progressions in the Julian calendar.
- **Rectified node:** a **Custom (rectified)** node option and a **Node** card with a slider
  between the mean and true nodes. Rahu and Ketu move live in every chart as you drag.

### Changed
- **Mercury in Virgo** shows as exalted from 0° to 15°, then moolatrikona to 20°, then own sign.
- **Dasha dates** show the day where the chart is, rather than in your computer's time zone.
- **The ephemeris search** follows your Calculation settings, so a time it finds matches a chart
  cast at that moment.
- **Panchottari's** description now says what it checks: the lagna's D12 is Cancer.
- The comparison in the Compare tab no longer freezes the window while it works.

### Fixed
- **Wrong-ayanamsa charts:** a chart cast while the ephemeris search ran could come out in the
  search's ayanamsa.
- **Safer saving:** settings and charts are saved so that a crash mid-save can't empty them, and a
  file that can't be read is kept aside instead of being overwritten.
- **Chara dasa seed:** choosing Lagna again after changing a strength now takes effect.
- **Sunrise near the poles:** the first sunrise after the polar night is found, so hora, ghati and
  bhava lagna are right for such births.
- **D5** placements exactly on a band edge.
- **A dasha reaching past the year 3000** no longer crashes the app.
- **Out-of-range coordinates** are refused with a clear message.
- **Dashas and mixed charts** no longer briefly show the previous scheme's or moment's periods when
  you switch quickly or rectify.
- **Rotated charts:** a right-click rotation no longer carries over to another chart on the annual
  tabs, or lights the "unsaved layout" dot.
- **Undo** puts a removed card back in its own workspace.
- **Southern and western coordinates** at exactly 0° keep their hemisphere while you type.
- **Rectify keys:** **[ ]** and **{ }** no longer nudge the time with ⌘ held, or behind an open
  dialog.
- **Categories:** a failed load can no longer lead to your categories being overwritten.

## [0.9.0] - 2026-12-08

### Changed
- **Annual and progressed charts on demand:** the **Tithi Pravesha**, **Tajaka** and
  **Progressions** tabs now wait for you to press **Compute** before casting. You can set the
  year, options or date first. Once computed, a tab stays up to date for that chart, including
  while you rectify the birth time; opening another chart puts it back to the button. Charts
  open and rectify faster as a result.

### Fixed
- **Smoother scrolling on Mac:** on 120 Hz displays the app now draws at the screen's full
  rate instead of 60 frames a second, so fast trackpad scrolling no longer stutters.
- Cards no longer draw a soft shadow, which made scrolling heavier.
- The Bhava Chalit chart could briefly show the previous varga's houses when switching vargas.

## [0.8.1] - 2026-11-25

### Fixed
- **Save button out of reach:** when the time zone warning showed in the birth-data sheet, the
  **Save** button could fall below the window. The sheet now scrolls, and so do the Special
  Points dialog and the chart card's dialog.
- Charts and dasha lists update in place instead of being rebuilt on every refresh.

## [0.8.0] - 2026-11-24

### Added
- **Age in the dashas:** every dasha period shows the native's age over it (**age 23–39**, or
  **age 23** within one year of life), counted from the natal birth, in every tab.

### Fixed
- **Crash when switching dashas:** changing the dasha type while a period was open could close
  the app. It no longer does.

## [0.7.0] - 2026-11-24

### Added
- **A new app icon:** a beam of light rising from the hills through the planets.
- **Chalit reference on the chart:** with Bhava Chalit on, the chart's button shows which body
  the houses are counted from (**Chalit · La**, **Chalit · Mo** …), set in **Calculation →
  Houses → Reference**.

## [0.6.0] - 2026-11-23

### Added
- **Arudha method in the Calculation menu:** **Calculation → Arudha Padas** chooses how the
  arudhas (A1–A12) are found, for every chart:
  - **Sign-based** (Jaimini counting);
  - **Degree-based** (PVR reflection);
  - **PVR Rao Varga** (new): in a divisional chart, houses count from the varga lagna but each
    house lord is read from the D1. For Scorpio and Aquarius, the stronger co-lord in the varga
    is used.

  The **AP** button on each chart still shows or hides them.

### Changed
- **Conditional dashas** follow PVR Rao's worked examples more closely, and a sign exchange
  with the 9th or 10th lord now counts.

### Fixed
- **Dashas stay open while rectifying:** expanded periods stay open and update their dates as
  the birth time changes.
- **Chart header:** the buttons stay on one line when the lagna is rotated.

## [0.5.0] - 2026-11-22

### Added
- **Circle chart:** a Western-style wheel in **View → Chart Style → Circle (Western)**:
  - the 1st house starts at 9 o'clock, with whole-sign houses;
  - a graduated zodiac ring with signs coloured by element;
  - each planet sits at its exact degree, labelled degree, sign and minutes, with crowded
    planets spread apart and pointers to their true positions;
  - a bold ascendant–descendant axis with its degree at the rim;
  - arudhas on a ring of their own.
- **Planet Symbols** in the **View** menu shows planet glyphs (☉ ☽ ♂ …) instead of two-letter
  names on every chart, and sign glyphs on the circle chart.
- **Cosmic** chart theme in **View → Chart Theme**: an indigo background with heavy cream
  lines and soft planet colours.

## [0.4.2] - 2026-11-22

### Changed
- The ascendant is labelled **As** on the charts (was ASC), matching the planets' two letters,
  so the degrees in its house line up with the rest.

### Fixed
- **South Indian charts:** house numbers sit further into each box's corner, so a crowded
  house no longer runs into its number.

## [0.4.1] - 2026-11-22

### Fixed
- **Windows:** **Check for Updates…** is back, at the bottom of the **File** menu. (The app
  still checks by itself each time it starts.)

## [0.4.0] - 2026-11-22

### Added
- **A menu bar inside the app** for **File**, **View** and **Calculation**, styled like the rest
  of the app, with submenus that open to the side. On Windows it replaces the old menu bar
  (the keyboard shortcuts still work); on macOS the system menu bar stays too.

### Changed
- **Degrees line up** in each house: every planet's degree starts at the same point, and
  chara karaka labels sit evenly over them.
- **Windows:** roomier planet rows in the charts, and slim rounded scrollbars that match the
  app.

### Fixed
- **Windows:** the underline marking a retrograde planet is a straight line instead of a
  jagged wave.

## [0.3.1] - 2026-11-22

### Fixed
- **South Indian charts** now keep every sign in its fixed place (Pisces top-left, running
  clockwise), with the ascendant in its own sign, instead of always putting the ascendant in
  the bottom-right corner. Each box shows its house number from the ascendant.

## [0.3.0] - 2026-11-22

### Added
- **Chart themes** in **View → Chart Theme**. Light stays the default; three dark variations
  are new: **Dark** (charcoal, matching the app's panels), **Midnight** (deep navy with gold
  lines) and **Ink** (near-black, high contrast), each with planet colours tuned to stay
  readable. Your choice is remembered.

## [0.2.0] - 2026-11-22

### Added
- **Up to 10 chart workspaces.** The Chart 1 / 2 / 3 buttons are now a dropdown where you can
  switch workspaces, rename them, delete them (with Undo) and add new ones.
- **Save layout** button in the toolbar. A dot on it, and on the tab's name, shows when the
  layout has unsaved changes.

### Changed
- Card layouts no longer save automatically. Save them with **Save layout**; **Reset** now
  returns to your last saved layout (with Undo) instead of the default.
- The app opens on a chart of the current moment in New Delhi.
- Cleaner toolbar icons, with hover and press feedback.

### Removed
- The ⏱ rectify button in the toolbar. Add the **Rectify time** card from the card palette
  instead; the `[` `]` `{` `}` keys still nudge the birth time.

## [0.1.1] - 2026-11-21

### Changed
- **Uranus, Neptune and Pluto** moved from the View menu to the **Calculation** menu. Your
  setting is kept.

## [0.1.0] - 2026-11-21

The first release, for macOS (Apple Silicon and Intel) and Windows.

### Added
- Natal charts in North or South Indian style, every divisional chart from D1 to D150 with
  JHora's calculation variants, mixed charts, and Bhava Chalit with JHora's house systems.
- Nakshatra, rasi and graha dashas with JHora's options, unlimited drill-down, and the
  conditional-dasha check.
- Tithi Pravesha and Tajaka annual charts, progressions, transits and ephemeris search.
- Aspects, ashtakavarga, shadbala, graha details, varga deities, yogas and eight chakras.
- Compare: patterns across a category of saved charts against a baseline.
- Special lagnas and upagrahas on the charts, nakshatra labels and chara karakas.
- Saved charts with categories, rectification, and customisable card workspaces.
- Automatic updates: the app checks at launch, and from **Check for Updates…** in the app menu.
