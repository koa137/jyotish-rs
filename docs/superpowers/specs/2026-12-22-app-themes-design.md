# App themes — short design

**Intent:** whole-app themes for more casual users, suggested by a user with two mockups: warm
cream and gold, and navy and gold. Only the colours are taken from the mockups; their button
changes are ignored.

**Decisions (the user's):** one Theme choice that styles the whole app. **System** (today's look,
following the OS light/dark setting) stays the default. Two themes to start: **Parchment** and
**Midnight**.

**Approach:** the UI's colours are already CSS variables (`--canvas`, `--panel`, `--fg`, `--accent`
and so on, in `App.css`). Each theme is another set of them, keyed on `:root[data-theme=…]`.
Rejected:
- restyling each screen separately: touches every screen;
- a stylesheet per theme: duplicates the CSS and drifts out of sync.

**Design:**
- **The menu:** View → Theme, with System, Parchment and Midnight as a radio group. The choice is
  saved in the app settings (`theme`).
- **Parchment** is a warm light palette and **Midnight** a navy-and-gold dark one. Both are used
  whatever the OS appearance.
- **Chart Theme gains "Match Theme",** which is the default. It gives System → the current Light
  charts, Parchment → a new cream-and-gold chart palette, and Midnight → the existing Midnight
  charts.
  - Picking a Theme resets Chart Theme to Match, so the charts follow.
  - Picking a specific chart theme afterwards overrides it.
- **The window's title bar:** light for Parchment, dark for Midnight, and the OS setting for
  System.
- **Only colours change;** layout, controls and fonts stay the same.
- **Verification:** the main screens are checked in both themes, and any colour hard-coded outside
  the variables is fixed.
