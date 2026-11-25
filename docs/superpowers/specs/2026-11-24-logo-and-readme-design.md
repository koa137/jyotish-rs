# New logo and README overhaul — design

Date: 2026-11-24 · Status: awaiting approval

## Intent

**Logo:**
- jyotish-rs needs a logo of its own. The desktop app still ships Tauri's default icon, and the website uses a small chart-diamond glyph.
- The user wants three things in it: light, planets, and a dark cosmic feel, seen from the ground looking up rather than from space.

**README:**
- The repo is private today, but the user plans to open-source it.
- The README is rewritten for its future public readers: astrologers deciding whether to try the app, and developers deciding whether to contribute.

## Logo

### What the user chose

- The chosen mockup is "H · Gentle S", from `.superpowers/brainstorm/…/logo-curved-beam.html`:
  - a night-sky tile, deep indigo at the top warming to dusky rose at the horizon, with a few faint stars;
  - a dark hill silhouette across the bottom, taken from mockup G;
  - a single thin beam of light rising from behind the hills and swaying in a gentle S;
  - three planets scattered off a straight line, which the beam passes through.
- **Beam:** it fades from warm gold at the bottom to violet at the top, with a soft glow.
- **Planets:** gold at the bottom, white in the middle and lavender at the top, each with a small halo.
- **Approach 1 (chosen):** one master SVG at 1024px for every large use, plus a simplified small SVG for 32px and below.

### Approaches considered

1. **A master SVG plus a simplified small SVG** (chosen). It stays crisp everywhere and is editable later. The small version stays legible at 16px.
2. **One SVG for everything.** Rejected: at 16px the blur and faint stars smear into a dark square.
3. **A painterly raster master.** Rejected: harder to edit, and the website can't use it as a crisp SVG.

### Deliverables

- `assets/logo/logo.svg` is the master, refined from H:
  - clean paths;
  - the macOS tile proportions (the rounded square inset in a 1024 canvas, per Apple's icon grid), so it sits right in the Dock;
  - no hard edges in the glow.
- `assets/logo/logo-small.svg` is for 32px and below:
  - a thicker beam;
  - glow drawn with plain shapes rather than a blur filter;
  - only one or two stars;
  - the same composition.
- **App icons:** a 1024px PNG is rendered from the master, then `bun tauri icon` regenerates every file in `desktop/src-tauri/icons/` (`.icns`, `.ico` and the PNGs).
  - Windows and the small PNGs use the small version wherever Tauri allows it.
- **Website:**
  - `site/favicon.svg` becomes the small logo;
  - the header mark in `site/index.html` uses it too;
  - the site's purple accent stays.

## README

### Approaches considered

1. **Lead with users, move the reference material into `docs/`** (chosen). The README reads on one screen and nothing is lost.
2. **Keep everything in the README, reordered.** Rejected: about 300 lines, with the release secrets in front of every visitor.
3. **A minimal README that points to the website.** Rejected: the site doesn't carry the detailed feature list.

### Structure

```
[logo]  jyotish-rs
Tagline (one line)
Download badges/links: macOS · Windows (latest release) · website
Screenshot: chart workspace, Einstein's chart

Why jyotish-rs        ~8 bullets (JHora-matched, every varga/dasha, Jaimini, native & fast, open source…)
Features at a glance  one line per area, linking to docs/FEATURES.md
Build from source     cargo + bun, a few lines
Architecture          crate tree (kept from the current README)
Contributing          short: issues/PRs welcome, tests must pass, reference sources
Data attribution · License (AGPL + the Swiss Ephemeris note, kept)
```

### Moves and keeps

- The current Features section moves to `docs/FEATURES.md` as it stands, with only light edits.
  - It also gains a line for the Rao varga arudha method.
  - The Cards table moves with it.
- The current Releasing section moves to `docs/RELEASING.md` unchanged.
- The crate tree, Data attribution and Licensing are kept and lightly tightened.
- The Status section's "alpha" note becomes one line under the tagline.

### Screenshot

- It shows the app with **Einstein's chart**, never one of the user's saved charts.
- It is captured from the running dev app and saved as `assets/screenshots/workspace.png`.

## Constraints

- Work goes on a branch with a PR, and the user merges.
- No release is made for this.
- The `.superpowers/` folder is added to `.gitignore`.

## Left to the builder

- Exact colour stops and glow sizes, within the H look.
- The tagline wording, with the user to review it.
- Whether the download links are badges or plain links.
