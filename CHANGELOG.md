# Changelog

What changed in each release of the jyotish-rs app. Every release needs a section here,
`## [x.y.z] - YYYY-MM-DD`, written for people who use the app. The release workflow publishes
the section as the release notes and in the in-app update, and refuses to release a version
without one.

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
