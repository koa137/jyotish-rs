# jyotish-rs public API — design

## Intent

Offer jyotish-rs's calculations as a public web API, so developers can get JHora-grade Vedic
calculations as JSON in any language without building the Rust engine. The user wants to test
whether there is interest cheaply: host it on a $5–15/month server, with a generous free tier and
a premium tier above it. The pitch against existing astrology APIs is depth and exactness:
every varga and variant, 40+ dashas, strengths, yogas (JHora's and Raman's), checked against
Jagannatha Hora, and open source so anyone can also run it themselves.

## Decisions (the user's)

- **Scope:** pretty much every calculation the app offers, with all its customisation:
  ayanamsa, node, per-varga calculation methods, chara karaka scheme, JHora's calculation
  preferences, calendar, sex.
- **Tiers are by volume only.** Every endpoint is available on the free tier up to a quota;
  premium buys more requests and higher rate limits. No endpoint is premium-only.
- **Hosting budget:** $5–15/month to start.
- **Approach A:** move the app's calculation commands into a shared crate that both the desktop
  app and a new axum web server call. Rejected: (B) the server depending on the desktop crate
  (drags Tauri and webview libraries onto a Linux server, tangles calculations with menus and
  settings); (C) copying the glue into the server (two copies drift, breaking the "matches
  JHora" promise).
- The repo is public (AGPL-3.0-only); the server is part of it and also AGPL.

## Stages

1. **Shared crate + endpoints** (this design, in detail): a working server anyone can run,
   plus a Docker image. No keys or quotas yet.
2. **API keys and volume quotas** (outline below).
3. **Hosting, public docs and billing** (outline below).

## Stage 1

### Crates

- **`crates/jyotish-service`** (new). Every calculation command in
  `desktop/src-tauri/src/lib.rs` moves here as a plain public function, together with the
  types it takes and returns (`BirthInput`, `DashaOpts`, `ChartResponse`, …) and the helpers
  they use (`ayanamsa_from_name`, `CALC_PREFS`, varga mapping, arudha and yoga-input building,
  …). Functions keep their current signatures minus Tauri; errors stay `Result<_, String>` or
  become a small error enum (builder's call). No Tauri, no I/O beyond what the engine crates
  already do.
- **`desktop/src-tauri`** keeps its `#[tauri::command]` functions as one-line delegations to
  `jyotish-service`, so the app's frontend is unchanged. App-only commands (settings, saved
  charts, categories and `analyze_category`, menus, windows) stay in the desktop crate.
- **`crates/jyotish-api`** (new binary). axum server exposing the service functions.

- **Presiding deities move to Rust** (user's decision). They are the one calculation that lives
  in the frontend (`desktop/src/lib/deities.ts`, used by the Deities card and Compare's deity
  metric). Port it to `jyotish-service` (or `jyotish-core`), add a service function returning
  the deities per varga for a chart, and switch the Deities card and Compare to call it through
  a new Tauri command. The port must reproduce `deities.ts` exactly: its vitest cases become
  Rust tests, and a parity test runs both over many charts before the TypeScript is deleted.

The move is mechanical but large (lib.rs is ~7,900 lines). Its tests move with the code they
test. The desktop app must behave identically afterwards: all existing Rust and vitest suites
pass unchanged apart from import paths.

### Endpoints

Versioned under `/v1`. Calculations are `POST` with a JSON body whose fields are the command's
parameters by name (e.g. `{"birth": {...}, "dasha": "Vimshottari", "opts": {...}}`), so the
request shapes are exactly what the app already sends.
Each endpoint's request and response JSON is the existing command's, so the app's DTOs become
the public `/v1` contract: changing one later means a `/v2` (or an additive, optional field). `birth` is the app's `BirthInput`.

| Endpoint | Service function (current command) |
|---|---|
| `GET /v1/health` | — |
| `GET /v1/options` | ayanamsas, nodes, `CALC_PREFS` (choices + defaults), varga list and methods (`list_varga_methods`), dashas (`list_dashas`), rasi dashas (`list_rasi_dashas`), nakshatras |
| `GET /v1/cities?q=&limit=` | `search_cities` (limit capped at 50) |
| `POST /v1/chart` | `cast_chart` |
| `POST /v1/chart/mixed` | `mixed_chart` |
| `POST /v1/transit` | `transit_chart` |
| `POST /v1/progression` | `progressed_chart` |
| `POST /v1/lagna-transit` | `lagna_transit` |
| `POST /v1/tithi-pravesha` | `tithi_pravesha` |
| `POST /v1/tajaka` | `tajaka_chart` |
| `POST /v1/dasha` | `get_dasha` |
| `POST /v1/dasha/expand` | `expand_dasha` |
| `POST /v1/dasha/conditional` | `assess_conditional_dashas` |
| `POST /v1/rasi-dasha` | `get_rasi_dasha` |
| `POST /v1/rasi-dasha/strengths` | `rasi_dasha_strengths` |
| `POST /v1/patyayini` | `get_patyayini` |
| `POST /v1/shadbala` | `get_shadbala` |
| `POST /v1/yogas` | `get_yogas` |
| `POST /v1/bhava-chalit` | `get_bhava_chalit` |
| `POST /v1/chakras` | `get_chakras` |
| `POST /v1/graha-details` | `graha_details` |
| `POST /v1/pushkara` | `pushkara_table` |
| `POST /v1/deities` | the new deities function |
| `POST /v1/node-span` | `node_span` |
| `POST /v1/ephemeris-search` | `search_ephemeris` |
| `POST /v1/dst-check` | `check_dst_warning` |

Any calculation command added to the app later gets an endpoint the same way.

### Behaviour

- **Errors:** malformed JSON or an unknown field value (bad varga code, unknown dasha, invalid
  date or time zone) → `400` with `{"error": "<message>"}` using the service's message. Anything
  unexpected → `500` with a generic message, logged server-side. A panic in a calculation must
  not take the server down (catch it, return 500).
- **Concurrency:** the Swiss Ephemeris is guarded by a global lock (`SWE_LOCK` in
  jyotish-ephemeris), so ephemeris work is serialised. Run calculations on blocking threads
  (`spawn_blocking`), never on the async runtime.
- **Limits (abuse guards, not tiers):** request body ≤ 64 KB; per-request timeout 10 s;
  ephemeris search range ≤ 10 years; dasha `expand` refuses spans shorter than one day (the
  server is stateless and can't know a span's level); city `limit` ≤ 50. Values configurable by
  environment variable.
- **Timeouts and overload** *(my call)*: a timed-out request gets `503` with `{"error": ...}`;
  the calculation itself is not cancelled (blocking work can't be, and adding cancellation to
  the engine would change calculations). Instead a semaphore caps concurrent calculations
  (default 4) and the queue behind it (default 32); a request that can't get a place gets `503`
  with `Retry-After` straight away, so runaway work can't pile up.
- **Measure it** *(my call)*: stage 1 ends with a small benchmark of each endpoint on the
  Einstein chart (time per request, single-threaded under `SWE_LOCK`), and the ephemeris-search
  range limit is set from it so a maximal search finishes inside the timeout. The results go in
  `docs/API.md` and show whether a 2-CPU box is enough.
- **CORS:** allow any origin (browser apps call it directly).
- **AGPL §13:** every response carries a `Link: <https://github.com/koa137/jyotish-rs>;
  rel="source"` header and `/v1/health` includes the source URL, so users of the service can
  get its code.
- **Configuration** by environment: `PORT` (default 8080), `JYOTISH_EPHE_PATH` (the `.se1`
  directory; the Docker image bundles `ephe/`), the limits above.
- **Logging:** one line per request (method, path, status, duration). No request bodies —
  they contain people's birth data.

### Packaging

- `Dockerfile` (multi-stage: build with Rust, run on a slim base) with the ephemeris files
  baked in. One `docker run -p 8080:8080 …` starts it.
- A CI job builds the image on pull requests (publishing an image is stage 3).

### Documentation

`docs/API.md`: how to run it, the endpoint table, the `birth` object and its options, one
worked example (Einstein's chart: `POST /v1/chart`), error format, limits. A generated OpenAPI
spec is stage 3.

### Tests

- Each endpoint answers a valid Einstein-chart request with `200` and the same JSON the service
  function returns (in-process axum tests, no network).
- Bad input returns `400` with a message; oversize body and over-range ephemeris search are
  refused.
- Desktop: existing suites pass unchanged.

## Stage 2 (outline): keys and quotas

- API keys sent as `Authorization: Bearer`. Free keys issued by a simple sign-up (email);
  requests without a key get a small per-IP allowance for trying it out.
- Per-key daily quota and per-minute rate limit; premium keys get higher numbers. `429` with
  `Retry-After` and `X-RateLimit-*` headers.
- Storage: SQLite on the server, or a hosted key service (Unkey or similar). Decide in stage 2.

## Stage 3 (outline): hosting, docs, billing

- One small VPS (Hetzner/Fly-class, 2 CPU / 4 GB) behind Cloudflare at `api.jyotish-rs.org`.
- Public docs page on the site with the OpenAPI spec; Docker image published for self-hosters.
- Premium billing via Stripe (or the key service's billing).

## Non-goals

- Interpretations, AI-written readings, chart images.
- Saved charts, accounts holding charts, or any storage of birth data.
- Western/KP/matching calculations the app doesn't have.
- Changing any calculation for the API's sake.

## Anti-goals

- The API and the app giving different answers for the same input.
- Logging or keeping users' birth data.
- A free tier so stingy that nobody can evaluate it.

## Left to the builder

- Exact module layout inside `jyotish-service`; error type; how `GET /v1/options` assembles
  its lists.
- Response field naming follows the existing DTOs as they serialise today.
