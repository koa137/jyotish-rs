# Custom Rectified Node Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A third node model, Custom (rectified), that places Rahu/Ketu a chosen fraction of the way from the mean to the true node, set from a slider card that recasts live.

**Architecture:** The ephemeris engine gains `NodeModel::Custom(u16)` (blend in per-mille) and blends the two Swiss Ephemeris nodes in `calc_graha`. The blend travels to the backend inside the existing `node` string as `"Custom:<permille>"`, so every command that already takes `node` gets it unchanged. The frontend keeps `node` ("Mean" | "True" | "Custom") and `nodeBlend` (0–1000) apart, persists both, and sends the combined wire string.

**Tech Stack:** Rust (swisseph via `sweph_sys`), Tauri v2, Solid 2 + TypeScript, Tailwind.

**Spec:** `docs/superpowers/specs/2026-12-08-rectified-node-design.md`

## Global Constraints

- Blend is an integer per-mille, 0 = Mean, 1000 = True (0.1% steps, ~6″).
- Rahu = mean + blend/1000 × (signed shortest arc mean → true), normalised to [0, 360).
- Speed = mean speed + blend/1000 × (true speed − mean speed). Ketu = Rahu + 180°, same speed.
- Wire format of the node name: `"Mean"`, `"True"`, or `"Custom:<0..=1000>"`; anything else → Mean (existing default).
- Setting is app-wide. Presets keep setting `"Mean"`/`"True"` and do not touch the saved blend.
- Menu label: **Custom (rectified)**. Card palette label: **Node**.

## Review Focus

- Mean and true nodes straddling 0° Aries (e.g. 359.5° / 0.8°): blend must go the short way, never through 180°. Test in Task 1.
- Malformed wire strings (`"Custom:"`, `"Custom:abc"`, `"Custom:5000"`): must not panic; abc/empty → Mean, out-of-range → clamped to 1000. Test in Task 2.
- Dragging fast must not leave the chart showing a stale blend: casts are debounced and the existing `castSeq` guard drops late results. Checked in Task 3's manual step.
- Settings saved by an older build (no `nodeBlend`) load as blend 0 (= Mean) without error. Test in Task 2 (serde default).
- A cast with refraction (apparent positions) must still work for Custom. Covered by Task 1 computing both nodes through the same path as today.

---

### Task 1: Engine blend

**Files:**
- Modify: `crates/jyotish-ephemeris/src/lib.rs` (`NodeModel` ~l.59, `body_id` ~l.365, `calc_graha` ~l.497, tests module)

**Interfaces:**
- Produces: `NodeModel::Custom(u16)` (per-mille, 0..=1000); `NodeModel` stays `Copy + Eq`.

- [ ] **Step 1: Write failing tests** in the existing tests module (use `serial()` guard like neighbours):

```rust
#[test]
fn custom_node_endpoints_match_mean_and_true() {
    let _g = serial();
    let jd = j2000_ut();
    let s = |node| Settings { node, ..Settings::default() };
    for g in [Graha::Rahu, Graha::Ketu] {
        let m = graha_position(jd, g, s(NodeModel::Mean)).unwrap();
        let t = graha_position(jd, g, s(NodeModel::True)).unwrap();
        let c0 = graha_position(jd, g, s(NodeModel::Custom(0))).unwrap();
        let c1 = graha_position(jd, g, s(NodeModel::Custom(1000))).unwrap();
        assert!((c0.longitude - m.longitude).abs() < 1e-9 && (c0.speed - m.speed).abs() < 1e-12);
        assert!((c1.longitude - t.longitude).abs() < 1e-9 && (c1.speed - t.speed).abs() < 1e-12);
    }
}

#[test]
fn custom_node_halfway_and_ketu_opposite() {
    // At blend 500 Rahu sits at the arc midpoint; Ketu is exactly opposite.
    // midpoint = mean + 0.5 * signed_arc(mean, true)
}

#[test]
fn blend_takes_short_way_across_aries() {
    assert!((blend_longitude(359.5, 0.8, 500) - 0.15).abs() < 1e-9);
    assert!((blend_longitude(0.8, 359.5, 500) - 0.15).abs() < 1e-9);
    assert!((blend_longitude(10.0, 12.0, 250) - 10.5).abs() < 1e-9);
}
```

- [ ] **Step 2:** `cargo test -p jyotish-ephemeris custom_node blend_takes` → fails to compile (no `Custom`, no `blend_longitude`).

- [ ] **Step 3: Implement.**
  - `NodeModel::Custom(u16)` with a doc comment (per-mille from mean to true).
  - `fn blend_longitude(mean: f64, true_: f64, permille: u16) -> f64`: signed arc = `((true_ - mean + 540.0) % 360.0) - 180.0`; result normalised with `normalize_degrees`.
  - In `calc_graha`, for Rahu/Ketu with `Custom(p)`: compute mean and true exactly as today (each through `calc_raw` + optional `refracted` with its own body id), then blend longitude and speed, then apply the Ketu +180°. `body_id` only needs Mean/True; make the Custom path not call it with Custom (e.g. `body_id` maps Custom to mean, and `calc_graha` branches before).
  - Clamp `p` to 1000.

- [ ] **Step 4:** `cargo test -p jyotish-ephemeris` → all pass.

- [ ] **Step 5: Commit** `feat(ephemeris): custom node blended between mean and true`

### Task 2: Backend wiring (name parsing, menu, settings, span command)

**Files:**
- Modify: `desktop/src-tauri/src/lib.rs`: `node_from_name` (~l.650), `AppSettings` (~l.3550), node menu builder (~l.6834), add command `node_span`, register it in the invoke handler.

**Interfaces:**
- Consumes: `NodeModel::Custom(u16)` (Task 1).
- Produces:
  - `node_from_name("Custom:620") == NodeModel::Custom(620)`.
  - Menu id `node:Custom`, emitting `menu-node` with payload `"Custom"` (existing handler path).
  - `AppSettings.node_blend: Option<u16>` (camelCase `nodeBlend`, `#[serde(default)]`).
  - `#[tauri::command] fn node_span(birth: BirthPayload) -> Result<NodeSpan, String>` with `#[serde(rename_all = "camelCase")] struct NodeSpan { mean: f64, true_node: f64 }`: Rahu's sidereal longitude under Mean and under True, using the birth's ayanamsa and other settings (build `Settings` as `cast_chart` does, then override `node`).

- [ ] **Step 1: Failing tests** (in the file's tests module):

```rust
#[test]
fn node_from_name_parses_custom() {
    assert_eq!(node_from_name("Mean"), NodeModel::Mean);
    assert_eq!(node_from_name("True"), NodeModel::True);
    assert_eq!(node_from_name("Custom:620"), NodeModel::Custom(620));
    assert_eq!(node_from_name("Custom:5000"), NodeModel::Custom(1000));
    assert_eq!(node_from_name("Custom:"), NodeModel::Mean);
    assert_eq!(node_from_name("Custom:abc"), NodeModel::Mean);
    assert_eq!(node_from_name("Custom"), NodeModel::Mean);
}

#[test]
fn old_settings_without_node_blend_load() {
    let s: AppSettings = serde_json::from_str(r#"{"node":"True"}"#).unwrap();
    assert_eq!(s.node_blend, None);
}
```

- [ ] **Step 2:** `cargo test -p desktop node_from_name old_settings` → fails.

- [ ] **Step 3: Implement** the parsing, the field, the third menu item `("Custom", "Custom (rectified)")` in the node loop, and `node_span`. Saving: `save_settings` already serialises `AppSettings`, so the new field persists once the frontend sends it.

- [ ] **Step 4:** `cargo test -p desktop` and `cargo clippy -p desktop` → pass, no new warnings.

- [ ] **Step 5: Commit** `feat(desktop): Custom node option, nodeBlend setting, node_span command`

### Task 3: Frontend: blend state, wire string, Node card

**Files:**
- Modify: `desktop/src/App.tsx` (node signal ~l.379, `castChart` birth ~l.773, `saveSettings` ~l.812, settings load ~l.1160, `menu-node` handler ~l.1031, preset apply ~l.1086, Compare settings ~l.1487, `EphemerisSearch` prop ~l.1495, chart context ~l.615)
- Modify: `desktop/src/chart/ChartContext.tsx` (add `nodeCtl`)
- Create: `desktop/src/cards/NodeCard.tsx`
- Modify: `desktop/src/workspace/layout.ts` (`CardType`, `TYPES`, `MIN_SIZE` {w:4,h:2}, `DEFAULT_SIZE` {w:5,h:2}), `desktop/src/workspace/Palette.tsx` (`{ type: "node", label: "Node" }` after Rectify time), `desktop/src/workspace/GridCard.tsx` (render `NodeCard`)
- Create: `desktop/src/lib/node.ts` + `desktop/src/lib/node.test.ts`

**Interfaces:**
- Consumes: wire format and `node_span` (Task 2).
- Produces:
  - `lib/node.ts`: `nodeWire(node: string, blend: number): string` → `"Custom:<blend>"` for Custom (blend rounded, clamped 0..1000), else `node`.
  - `ChartCtx.nodeCtl?: { node: () => string; blend: () => number; setBlend: (permille: number) => void }`.

- [ ] **Step 1: Failing test** `lib/node.test.ts`:

```ts
expect(nodeWire("Mean", 620)).toBe("Mean");
expect(nodeWire("True", 620)).toBe("True");
expect(nodeWire("Custom", 620)).toBe("Custom:620");
expect(nodeWire("Custom", 1200)).toBe("Custom:1000");
expect(nodeWire("Custom", 62.4)).toBe("Custom:62");
```

- [ ] **Step 2:** `npx vitest run src/lib/node.test.ts` → fails.

- [ ] **Step 3: Implement.**
  - `nodeWire` in `lib/node.ts`.
  - App: `const [nodeBlend, setNodeBlend] = createSignal(0)`; every place that sends `node()` to the backend sends `nodeWire(node(), nodeBlend())` instead (castChart, Compare settings, EphemerisSearch prop). `saveSettings` adds `nodeBlend`; settings load reads it. Presets leave `nodeBlend` alone.
  - `nodeCtl.setBlend(p)`: set blend; if `node()` isn't "Custom", set it to "Custom" and check the menu item (emit the same path the menu uses: add a tiny `set_node_menu(id)` command calling `check_only(&checks.node, ...)`, or reuse an existing sync if one exists); save settings; recast debounced at 120 ms like `rectTimer` (own timer).
  - `NodeCard`: a range input 0–1000 (step 1) between labels Mean/True, the percentage, current Rahu/Ketu sign + degree from `ctx.chart()`, and both endpoints from `invoke("node_span", { birth: ctx.castBirth() })` (refetch when `castBirth` changes; use `createFetched` from `lib/fetched`). Shows "Unavailable here." when `ctx.nodeCtl` is absent, as RectifyCard does. Annual/progression contexts spread `props.natal`, so they inherit `nodeCtl`.

- [ ] **Step 4:** `npx tsc --noEmit -p .`, `npm run lint`, `npx vitest run` → all pass.

- [ ] **Step 5: Manual check** (user, in `tauri dev`): add the Node card; dragging moves Rahu/Ketu in D1 and a D60 card together; at 0% matches Mean, at 100% matches True; menu shows Custom checked; restart keeps the position; fast drags settle on the final position.

- [ ] **Step 6: Commit** `feat(desktop): Node card to rectify Rahu/Ketu between mean and true`
