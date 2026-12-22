# Public API, stage 1 — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A self-hostable jyotish-rs web API (axum) whose endpoints run the exact calculation code the desktop app runs.

**Architecture:** The calculation commands in `desktop/src-tauri/src/lib.rs` move to a new
`crates/jyotish-service` crate; the Tauri commands become one-line delegations. The varga
presiding deities move from TypeScript to `jyotish-core`. A new `crates/jyotish-api` binary
wraps the service functions as `/v1` endpoints, packaged as a Docker image.

**Tech Stack:** Rust 1.90 workspace, axum 0.8, tokio, tower-http (cors, limit, trace), Tauri v2 + Solid.js (desktop), bun/vitest, Docker.

**Spec:** `docs/superpowers/specs/2026-12-21-public-api-design.md`

## Global Constraints

- The desktop app behaves identically: every existing Rust and vitest suite passes, changing only import paths (and the deity call sites in Task 3).
- No calculation changes for the API's sake. Lenient app parsing (an unknown ayanamsa → Lahiri) stays in the service; strictness lives in the API's validation layer.
- Request JSON field names are what the app's `invoke` calls send: top-level parameters camelCase (`spanStart`, `annualDays`, `houseRule`, `grahaOptions`), `birth` as `BirthInput` serialises today (snake_case: `varga_methods`, `karaka_scheme`). Responses are the existing DTOs unchanged.
- Limits (env-configurable): body ≤ 64 KB; timeout 10 s → 503; ephemeris search ≤ 10 years (revised by the Task 6 benchmark); dasha `expand` refuses spans < 1 day; city `limit` ≤ 50; 4 concurrent calculations, 32 queued, else immediate 503 + `Retry-After`.
- Every response: `Link: <https://github.com/koa137/jyotish-rs>; rel="source"`. CORS: any origin.
- Never log request bodies (birth data). One log line per request: method, path, status, duration.
- Config env: `PORT` (8080), `JYOTISH_EPHE_PATH`, `JYOTISH_MAX_BODY`, `JYOTISH_TIMEOUT_SECS`, `JYOTISH_MAX_SEARCH_YEARS`, `JYOTISH_MAX_CONCURRENT`, `JYOTISH_MAX_QUEUE`.
- Before every commit: `cargo fmt`, and in `desktop/` `bun run fmt` (oxfmt). Clippy stays at the current baseline (15 warnings). Use bun, never npm/npx.
- New crates: `license.workspace = true`, `edition.workspace = true`; add both to workspace `members` and `default-members`.

## Review Focus

1. **A misspelt option is silently ignored.** `ayanamsa: "Lahri"` casts Lahiri; `node: "true"` casts Mean; `ayanamasa` (key typo) is dropped. API users expect a 400 naming the field. → Task 4 tests `rejects_unknown_ayanamsa_node_and_birth_keys`.
2. **Bad places and times.** Unknown time zone, a local time in a DST gap, latitude 95, month 13 → 400 with a message, never 500 or a crash. → Task 4 test `rejects_bad_place_and_time`.
3. **Dates outside the ephemeris** (year −20000 or 30000) → 400 or 500 with a JSON error, and the server keeps answering. → Task 4 test `out_of_range_dates_do_not_kill_the_server`.
4. **Concurrent requests with different ayanamsas** must each get their own zodiac (the Swiss Ephemeris holds global sidereal mode). → Task 5 test `concurrent_mixed_ayanamsas_match_serial`.
5. **Deity boundaries** (a planet exactly on 0°, a division edge, 359.9999°) must match the TypeScript exactly. → Task 2 fixture covers every division edge ± 1e-7.

---

### Task 1: `jyotish-service` crate — move the calculations

**Files:**
- Create: `crates/jyotish-service/Cargo.toml`, `crates/jyotish-service/src/lib.rs` and topic modules (layout is the builder's; suggested: `birth.rs`, `chart.rs`, `dasha.rs`, `rasi_dasha.rs`, `strength.rs`, `yogas.rs`, `chakras.rs`, `annual.rs`, `search.rs`, `options.rs`)
- Modify: `Cargo.toml` (workspace members), `desktop/src-tauri/Cargo.toml` (depend on it), `desktop/src-tauri/src/lib.rs`

**Interfaces:**
- Produces (all `pub` in `jyotish_service`, same signatures as today minus Tauri):
  `cast_chart, mixed_chart, transit_chart, progressed_chart, lagna_transit, node_span, check_dst_warning, tithi_pravesha, tajaka_chart, get_dasha, expand_dasha, assess_conditional_dashas, get_rasi_dasha, rasi_dasha_strengths, get_patyayini, get_shadbala, get_yogas, get_bhava_chalit, get_chakras, graha_details, pushkara_table, search_cities, list_dashas, list_rasi_dashas, list_nakshatras, list_varga_methods`, and `search_ephemeris(input: EphemerisSearchInput) -> Result<Vec<EphemerisMatch>, String>` (the current `search_ephemeris_inner`, synchronous).
- Produces: every type those take or return, `pub` with `Serialize`/`Deserialize` as today; `BirthInput` fields `pub`; `pub const CALC_PREFS`, `pub fn ayanamsa_from_name`, `pub fn node_from_name`, and new `pub const AYANAMSA_NAMES: &[&str]` (the names `ayanamsa_from_name` matches, plus `"Lahiri"`).
- Stays in desktop: settings, saved charts, categories, `analyze_category`/`run_analysis`, menus, windows, `run()`.

- [ ] **Step 1:** Create the crate (deps: serde, serde_json, chrono, chrono-tz, the four engine crates). Add `AYANAMSA_NAMES` with a test `ayanamsa_names_all_parse_to_distinct_schemes` (every name maps to a different `Ayanamsa`, and `"Lahiri"` to `Lahiri`). Run `cargo test -p jyotish-service` → FAIL (const missing), then add it → PASS.
- [ ] **Step 2:** Move the calculation commands, their types and helpers into the crate verbatim, deleting `#[tauri::command]`. Move the tests in `mod tests` that exercise moved code with them; tests of app-only code stay.
- [ ] **Step 3:** In `desktop/src-tauri/src/lib.rs` each moved command becomes a `#[tauri::command]` wrapper calling `jyotish_service::…`; `search_ephemeris` keeps its `spawn_blocking`.
- [ ] **Step 4:** Verify. Run: `cargo test -p jyotish-service && cargo test -p desktop && cd desktop && bun run test && bun run typecheck`. Expected: all pass; total Rust test count across the two crates equals the desktop count before the move (record both numbers in the commit message). `cargo clippy --workspace` at baseline.
- [ ] **Step 5:** Commit `refactor: move calculation commands into jyotish-service`.

### Task 2: Presiding deities in Rust

**Files:**
- Create: `crates/jyotish-core/src/deities.rs`; `desktop/scripts/deity-fixture.ts`
- Modify: `crates/jyotish-core/src/lib.rs`
- Test: in `deities.rs`; ignored parity test `crates/jyotish-core/tests/deities_parity.rs`

**Interfaces:**
- Produces in `jyotish_core::deities`:
  - `#[derive(Serialize, Clone, Debug, PartialEq)] pub struct Deity { pub name: &'static str, pub description: String, #[serde(skip_serializing_if = "Option::is_none")] pub division: Option<u8>, #[serde(skip_serializing_if = "Option::is_none")] pub meta: Option<String> }`
  - `pub const DEITY_VARGAS: [(&str, &str); 14]` — `(code, name)` in the order of `deities.ts`.
  - `pub fn deity_for(code: &str, d1_longitude: f64) -> Option<Deity>`
  - `pub fn d60_deity_descriptions() -> BTreeMap<&'static str, String>`

- [ ] **Step 1:** Port the 7 vitest cases in `desktop/src/lib/deities.test.ts` as Rust tests with the same inputs and expected values. Run `cargo test -p jyotish-core deities` → FAIL (module missing).
- [ ] **Step 2:** Port `deities.ts` (tables and `deityFor` logic, including the D45 movable/fixed/dual start, D30 bands, the `clamp` on D60, and `reversed` lists for even signs). Run → PASS.
- [ ] **Step 3:** Write `desktop/scripts/deity-fixture.ts` (run with `bun`): for every `DEITY_VARGAS` code, longitudes = every division edge of every sign ± 1e-7, each sign's 0° and 29.9999999°, 359.9999999, −0.5, 720.25, and a 0.05° grid; writes `[{code, lon, deity}]` JSON (deity as `deityFor` returns, or null) to the path in argv. Write `tests/deities_parity.rs` `#[ignore] deities_match_typescript` that reads the file at `JYOTISH_DEITY_FIXTURE` and asserts every row equals `deity_for` (serialised), reporting the first 20 mismatches.
- [ ] **Step 4:** Run: `cd desktop && bun scripts/deity-fixture.ts ../target/deity-fixture.json && cd .. && JYOTISH_DEITY_FIXTURE=target/deity-fixture.json cargo test -p jyotish-core --test deities_parity -- --ignored`. Expected: PASS, 0 mismatches. Record the row count in the commit message.
- [ ] **Step 5:** Commit `feat: varga presiding deities in jyotish-core`.

### Task 3: The app uses the Rust deities

**Files:**
- Modify: `crates/jyotish-service` (deity functions), `desktop/src-tauri/src/lib.rs` (commands + handler list), `desktop/src/cards/DeitiesCard.tsx`, `desktop/src/compare/analysis.ts`, `desktop/src/compare/analysis.test.ts`, `desktop/src/compare/CompareView.tsx`, `desktop/src/lib/types.ts`
- Delete: `desktop/src/lib/deities.ts`, `desktop/src/lib/deities.test.ts` (the fixture script moves its import to a copy kept only under git history — delete the script too once the parity test has passed; note the fixture command in the commit message)

**Interfaces:**
- Consumes: Task 2's `jyotish_core::deities`.
- Produces in `jyotish_service`:
  - `pub fn deities_for(varga: &str, longitudes: &[f64]) -> Result<Vec<Option<Deity>>, String>` (unknown varga → Err)
  - `#[derive(Serialize)] pub struct DeityOptions { pub vargas: Vec<VargaName>, pub d60_descriptions: BTreeMap<&'static str, String> }` with `pub fn deity_options() -> DeityOptions`
  - `#[derive(Serialize)] #[serde(rename_all = "camelCase")] pub struct DeityRow { pub body: String, pub longitude: f64, pub varga: String, pub deity: Deity }` and `pub fn deities(birth: BirthInput, varga: Option<String>) -> Result<Vec<DeityRow>, String>` (bodies: Ascendant, Sun … Ketu, from the D1 cast; `None` = all 14 vargas)
- Tauri commands: `deities_for(varga: String, longitudes: Vec<f64>)`, `deity_options()`.
- `analysis.ts`: `deityBodyCells(res: AnalysisResponse, deityOf: (lon: number) => Deity | null)`. `CompareView` fetches all category and baseline longitudes in one `deities_for` call when the result or deity varga changes, and passes a lookup.

- [ ] **Step 1:** Rust test `deities_cover_every_body_and_varga` (Einstein chart: `deities(birth, None)` gives 10 bodies × 14 vargas = 140 rows; `deities(birth, Some("D99"))` is Err). Update `analysis.test.ts` to pass a fake `deityOf`. Run → FAIL.
- [ ] **Step 2:** Implement the service functions and Tauri commands; switch `DeitiesCard` (vargas from `deity_options`, rows from `deities_for`) and Compare. Delete `deities.ts`, its test and the fixture script.
- [ ] **Step 3:** Run: `cargo test -p jyotish-service && cargo test -p desktop && cd desktop && bun run test && bun run typecheck && bun run lint && bun run fmt:check`. Expected: all pass, no remaining import of `lib/deities`.
- [ ] **Step 4:** Commit `refactor: the app reads presiding deities from Rust`.

### Task 4: `jyotish-api` server core

**Files:**
- Create: `crates/jyotish-api/Cargo.toml`, `src/lib.rs` (`Config`, `app`), `src/main.rs`, `src/error.rs`, `src/validate.rs`, `src/limits.rs`, `src/routes/*.rs`
- Test: `crates/jyotish-api/tests/core.rs`

**Interfaces:**
- Produces:
  - `pub struct Config { pub ephe_path: Option<String>, pub max_body: usize, pub timeout: Duration, pub max_search_years: u32, pub max_concurrent: usize, pub max_queue: usize }` with `Config::from_env()` and `Default` (64 KB, 10 s, 10, 4, 32).
  - `pub fn app(config: Config) -> axum::Router`
  - `pub async fn run_calc<T: Serialize + Send + 'static>(state, f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Response` — semaphore admission (else 503 + `Retry-After: 1`), `spawn_blocking`, `catch_unwind` (panic → 500), timeout (→ 503), `Err(msg)` → 400 `{"error": msg}`, `Ok` → 200 JSON. Every route uses it.
  - `validate::birth(raw: &serde_json::Value) -> Result<BirthInput, String>`: rejects unknown keys (the `BirthInput` field list), ayanamsa not in `AYANAMSA_NAMES`, node not `Mean`/`True`/`Custom:<0..=1000>`, calc keys/values not in `CALC_PREFS`, varga method codes/numbers not in `list_varga_methods()`, karaka scheme ∉ {2,3,7,8}, calendar ∉ {Gregorian, Julian}, sex ∉ {Male, Female}, |lat| > 90, |lon| > 180, unknown IANA zone (fixed `UTC±hh:mm` offsets allowed, as the app accepts), invalid date/time.
  - Routes here: `GET /v1/health` → `{"status":"ok","version":<crate version>,"source":"https://github.com/koa137/jyotish-rs"}`; `GET /v1/options` → `{ayanamsas, nodes, calcPrefs: [{group,key,label,choices:[{value,label}],default}], vargaMethods, dashas, rasiDashas, nakshatras, deities: DeityOptions}`; `GET /v1/cities?q=&limit=`; `POST /v1/chart`.
- Layers: CORS any origin; body limit; `Link` header on every response; one log line per request without bodies (`tracing`).

- [ ] **Step 1:** Tests in `tests/core.rs` (in-process via `tower::ServiceExt::oneshot`), each with Einstein's birth as a shared test helper `einstein()` (`1879-03-14 11:30:00`, timezone `Europe/Berlin` (chrono-tz gives Berlin LMT for 1879, which is fine: the test compares against the service with the same input), latitude 48.3984, longitude 9.9916, all options default):
  - `health_reports_version_and_source`
  - `options_list_every_choice` (27 ayanamsas incl. Lahiri, `calcPrefs` length = `CALC_PREFS.len()`, 14 deity vargas)
  - `chart_matches_the_service` (200; body JSON == `serde_json::to_value(jyotish_service::cast_chart(birth))`)
  - `cities_limit_is_capped` (`limit=500` → ≤ 50 results)
  - `rejects_unknown_ayanamsa_node_and_birth_keys` (Review Focus 1: each → 400 whose `error` names the field)
  - `rejects_bad_place_and_time` (Review Focus 2)
  - `out_of_range_dates_do_not_kill_the_server` (Review Focus 3: year −20000 and 30000 → 400/500 JSON; a following valid chart → 200)
  - `oversize_body_is_refused` (65 KB → 413)
  - `overload_returns_503_with_retry_after` (Config max_concurrent 1, max_queue 0, a blocking calc held by a test closure via `run_calc`; second → 503 with `Retry-After`)
  - `every_response_links_the_source_and_allows_cors` (Link header present; `Origin` request gets `access-control-allow-origin: *`)
  Run `cargo test -p jyotish-api` → FAIL.
- [ ] **Step 2:** Implement until PASS. `main.rs`: `Config::from_env()`, set the ephemeris path if given, bind `0.0.0.0:$PORT`, graceful shutdown on SIGTERM.
- [ ] **Step 3:** Run: `cargo test -p jyotish-api && cargo clippy -p jyotish-api -- -D warnings`. Expected: PASS, no warnings.
- [ ] **Step 4:** Commit `feat: jyotish-api server core`.

### Task 5: All calculation endpoints

**Files:**
- Modify: `crates/jyotish-api/src/routes/*.rs`, `src/lib.rs`
- Test: `crates/jyotish-api/tests/endpoints.rs`

**Interfaces:**
- Consumes: Task 4's `run_calc`, `validate::birth`; Task 1/3 service functions.
- Produces: the spec's endpoint table, bodies as camelCase objects of the command's parameters (`/v1/transit`'s birth is `natal`; `/v1/ephemeris-search` takes the `EphemerisSearchInput` object directly). Extra checks: ephemeris search span ≤ `max_search_years` (else 400); `dasha/expand` with `spanEnd − spanStart < 1.0` → 400.

- [ ] **Step 1:** In `tests/endpoints.rs`, one table-driven test `every_endpoint_matches_the_service`: for each endpoint a request body (Einstein; Vimshottari; D9; year 2026 for annual endpoints; a Sun-into-Aries search over 2026) and the expected JSON from calling the service function directly; assert 200 and equality. Plus `search_range_is_capped`, `expand_refuses_sub_day_spans`, and `concurrent_mixed_ayanamsas_match_serial` (Review Focus 4: 40 concurrent `/v1/chart` requests alternating Lahiri / Raman / Tropical, each equal to its serial answer). Run → FAIL.
- [ ] **Step 2:** Implement the routes. Run `cargo test -p jyotish-api` → PASS.
- [ ] **Step 3:** Commit `feat: every calculation endpoint`.

### Task 6: Benchmark, Docker, CI, docs

**Files:**
- Create: `crates/jyotish-api/examples/bench.rs`, `Dockerfile`, `.dockerignore`, `docs/API.md`
- Modify: `.github/workflows/check.yml` (docker build job), `README.md` (link to `docs/API.md`), `crates/jyotish-api/src/lib.rs` (search-years default if the benchmark says so)

- [ ] **Step 1:** `bench.rs`: with the bundled `ephe/` path, time each service function behind each endpoint on Einstein's chart (median of 20 runs, release build) and a maximal ephemeris search; print a markdown table. Run: `cargo run --release -p jyotish-api --example bench`. Set the default `max_search_years` to the largest whole number of years whose search finishes in ≤ 5 s on this machine (half the timeout); keep 10 if it fits.
- [ ] **Step 2:** `Dockerfile`: build stage `rust:1.90-slim-bookworm` (with `build-essential` for the Swiss Ephemeris C code), `cargo build --release -p jyotish-api`; runtime `debian:bookworm-slim`, non-root user, `ephe/` copied to `/app/ephe`, `ENV JYOTISH_EPHE_PATH=/app/ephe PORT=8080`, `EXPOSE 8080`. Run: `docker build -t jyotish-api . && docker run -d -p 8080:8080 --name jyapi jyotish-api && curl -s localhost:8080/v1/health && docker rm -f jyapi`. Expected: health JSON. (If Docker isn't installed locally, the CI job is the check.)
- [ ] **Step 3:** CI: a `docker` job in `check.yml` that runs `docker build .` on pull requests (no push).
- [ ] **Step 4:** `docs/API.md`: running it (Docker and `cargo run`), the endpoint table, the `birth` object and every option (pointing to `/v1/options`), a worked `POST /v1/chart` example for Einstein with a trimmed response, the error format, limits and env vars, the benchmark table, the AGPL source note.
- [ ] **Step 5:** Run every suite: `cargo test --workspace && cd desktop && bun run test && bun run typecheck && bun run lint && bun run fmt:check`, `cargo fmt --check`, clippy at baseline. Commit `feat: API benchmark, Docker image and docs`.
