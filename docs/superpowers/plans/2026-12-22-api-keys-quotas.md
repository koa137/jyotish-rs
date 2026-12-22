# API keys and quotas (stage 2): implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give `jyotish-api` optional API keys:
- a 5-a-day allowance with no key;
- emailed free keys and hand-issued premium keys, each with daily and per-minute quotas;
- an admin tool;
- a draft sign-up page.

**Architecture:**
- A SQLite store (`db.rs`) holds keys, per-address daily usage and hashed sign-up records.
- A quota middleware resolves the caller (a Bearer key or the client IP), applies the limits and
  sets the `X-RateLimit-*` headers.
- `POST /v1/keys` creates keys and emails them through a `Mailer` trait (Resend, stdout, or a test
  capture).
- `jyotish-api admin …` subcommands work on the same database.
- Everything is off unless `JYOTISH_REQUIRE_KEYS=true`.

**Tech Stack:** axum 0.8, tokio, rusqlite (bundled), sha2, rand, reqwest (rustls, json) for Resend.

**Spec:** `docs/superpowers/specs/2026-12-22-api-keys-quotas-design.md`

## Global Constraints

- **Keys off by default.** With `JYOTISH_REQUIRE_KEYS` unset or false, the server behaves exactly
  as in stage 1: no database is opened, no limits beyond stage 1's, and `/v1/keys` → 404. Every
  stage 1 test passes unchanged.
- **Key format and storage:**
  - A key is `jrs_` + 32 base62 characters from a CSPRNG.
  - Only its SHA-256 hex is stored, plus a 12-character display prefix (`jrs_` + 8).
- **Never in logs or output:** raw keys, email addresses and request bodies. The only exception is
  the stdout mailer's message and `admin issue`'s printed key.
- **Not counted:** `GET /v1/health`, `GET /v1/options` and `POST /v1/keys`. Every other path
  counts 1.
- **Defaults** (each an environment variable):

  | Variable | Default |
  |---|---|
  | `JYOTISH_ANON_PER_DAY` | 5 |
  | `JYOTISH_FREE_PER_DAY` | 1000 |
  | `JYOTISH_FREE_PER_MIN` | 60 |
  | `JYOTISH_PREMIUM_PER_DAY` | 50000 |
  | `JYOTISH_PREMIUM_PER_MIN` | 600 |
  | `JYOTISH_DB` | `jyotish-api.db` |
  | `JYOTISH_TRUST_PROXY_HEADER` | unset |
  | `RESEND_API_KEY` | unset (stdout mailer) |
  | `JYOTISH_EMAIL_FROM` | `jyotish-rs API <api@jyotish-rs.org>` |
  | `JYOTISH_SIGNUP_URL` | `https://jyotish-rs.org/api` |

- **Days are UTC.** `X-RateLimit-Reset` is the number of seconds until the next UTC midnight.
- **Sign-up limits:**
  - 3 emails per address per day and 5 sign-ups per IP per day.
  - Over a limit, or with the honeypot `website` filled, the response is the same `202` and no
    email is sent.
- **Before every commit:** run `cargo fmt`. Clippy stays at the baseline of 15.

## Review Focus

1. **Two concurrent requests near the daily limit** must not both pass when only one slot is
   left. The check-and-increment is atomic. → Task 2: `concurrent_requests_cannot_overshoot_the_quota`.
2. **The UTC day rolls over while the server runs.** Counts reset at midnight without a restart.
   → Task 2: `counts_reset_at_utc_midnight`, using an injectable clock.
3. **A forged `CF-Connecting-IP` on a server that doesn't trust it** must not dodge the anonymous
   limit. → Task 2: `untrusted_proxy_header_is_ignored`.
4. **A pending key used while the old key is also in use.** After the pending key's first use the
   old key gets 401, and the address's count carries over. → Task 3:
   `pending_key_activates_and_inherits_tier_and_count`.
5. **Sign-up responses look the same for a known and an unknown address** (status and body), so
   they can't be used to probe who has signed up. → Task 3:
   `signup_response_is_identical_for_new_and_known_addresses`.

---

### Task 1: Key store

**Files:**
- Create: `crates/jyotish-api/src/db.rs`, `crates/jyotish-api/src/keys.rs`
- Modify: `crates/jyotish-api/Cargo.toml` (add `rusqlite` with `bundled`, `sha2`, `rand`)
- Modify: `crates/jyotish-api/src/lib.rs` (`pub mod db; pub mod keys;`)

**Interfaces (produces):**
- **In `keys.rs`:**
  - `pub fn generate() -> String`
  - `pub fn hash(key: &str) -> String` (SHA-256 hex)
  - `pub fn prefix(key: &str) -> String` (the first 12 characters)
  - `pub fn looks_like_key(s: &str) -> bool`
- **In `db.rs`:**
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Tier { Free, Premium }`, with `as_str` and `parse`.
  - `#[derive(Clone, Debug)] pub struct KeyRow { pub id: i64, pub prefix: String, pub email: String, pub tier: Tier, pub created_at: i64, pub activated_at: Option<i64>, pub revoked_at: Option<i64> }`
  - `pub struct Db` wraps `Mutex<rusqlite::Connection>`.
- **`Db` methods:**

  | Method | Does |
  |---|---|
  | `open(path: &str) -> Result<Db, String>` | WAL mode; creates the `keys`, `usage` and `signups` tables |
  | `open_in_memory() -> Result<Db, String>` | For tests |
  | `create_key(&self, email: &str, tier: Tier, active: bool, now: i64) -> Result<String, String>` | Returns the raw key. With `active == true`, it revokes the address's other keys. |
  | `find(&self, key: &str) -> Result<Option<KeyRow>, String>` | Looks up by hash |
  | `activate(&self, id: i64, now: i64) -> Result<(), String>` | Activates the key and revokes the address's other keys. The new key takes the tier of the most recent previously active key for that address. |
  | `active_key_for(&self, email: &str) -> Result<Option<KeyRow>, String>` | |
  | `revoke(&self, prefix: &str, now: i64) -> Result<KeyRow, String>` | Errors on an unknown prefix, and on an ambiguous prefix with a message listing the matches |
  | `set_tier(&self, prefix: &str, tier: Tier) -> Result<KeyRow, String>` | Same prefix errors as `revoke` |
  | `list(&self) -> Result<Vec<(KeyRow, Option<String>)>, String>` | The `String` is the last day used |
  | `take(&self, who: &str, day: &str, limit: u32) -> Result<Option<u32>, String>` | Atomically increments `usage(who, day)` if below `limit` and returns the new count, or `None` when full. `who` is an email address, or `"anonymous"` for the total (which has no limit; pass `u32::MAX`). |
  | `usage(&self, days: u32, today: &str) -> Result<Vec<UsageDay>, String>` | |
  | `record_signup(&self, ip_hash: &str, email_hash: &str, now: i64)` | |
  | `signups_since(&self, ip_hash: Option<&str>, email_hash: Option<&str>, since: i64) -> Result<u32, String>` | |
  | `forget(&self, email: &str) -> Result<usize, String>` | Deletes the address's keys and usage rows |
  | `prune(&self, now: i64) -> Result<(), String>` | Deletes usage older than 400 days and signups older than 2 days |

- `pub struct UsageDay { pub day: String, pub anonymous: u64, pub free: u64, pub premium: u64, pub top: Vec<(String, u64)> }`
  - `top` holds the busiest addresses, shown as their key prefixes.

- [ ] **Step 1: Write the failing tests in `db.rs` (`#[cfg(test)]`).**
  - `generated_keys_are_unique_and_well_formed`: 1,000 keys, all distinct, `jrs_` + 32 base62 characters, and `looks_like_key` holds for each.
  - `only_the_hash_is_stored`: after `create_key`, no column of `keys` contains the raw key.
  - `a_new_active_key_revokes_the_previous_one`.
  - `activation_inherits_tier`: a premium key; then a pending free key for the same address; `activate` → the new key is premium and the old key is revoked.
  - `take_stops_at_the_limit`: `limit = 3` → `Some(1)`, `Some(2)`, `Some(3)`, `None`.
  - `ambiguous_prefixes_are_refused`: two keys with a forced common prefix (insert rows directly) → `revoke` returns an `Err` naming both.
  - `forget_deletes_keys_and_usage`.
  - `prune_drops_old_rows`.
- [ ] **Step 2:** Run `cargo test -p jyotish-api db::`. Expected: FAIL (the module is missing).
- [ ] **Step 3:** Implement `keys.rs` and `db.rs`.
  - `take` runs inside a transaction:
    `INSERT … ON CONFLICT DO UPDATE SET count = count + 1 WHERE count < ?limit RETURNING count`.
- [ ] **Step 4:** Run `cargo test -p jyotish-api`. Expected: PASS, including all stage 1 tests.
- [ ] **Step 5:** Commit `feat(api): key store`.

### Task 2: Quotas

**Files:**
- Create: `crates/jyotish-api/src/quota.rs`
- Modify: `crates/jyotish-api/src/lib.rs` (Config fields, AppState, the layer in `app`)
- Modify: `crates/jyotish-api/src/main.rs` (`into_make_service_with_connect_info::<SocketAddr>()`)
- Test: `crates/jyotish-api/tests/quota.rs`

**Interfaces:**
- **Consumes:** Task 1's `Db`, `Tier` and `keys::*`.
- **Produces, in `lib.rs`:**
  - `Config` gains these fields:
    - `require_keys: bool`
    - `db_path: String`
    - `anon_per_day: u32`
    - `free_per_day: u32`, `free_per_min: u32`
    - `premium_per_day: u32`, `premium_per_min: u32`
    - `trust_proxy_header: Option<String>`
    - `signup_url: String`
    - `email_from: String`
    - `resend_api_key: Option<String>`

    Read them in `Config::from_env`, with the defaults from Global Constraints.
  - `pub trait Clock: Send + Sync { fn now(&self) -> i64; }` (Unix seconds), with a `SystemClock`.
  - `pub fn app_with(config: Config, db: Option<Arc<Db>>, clock: Arc<dyn Clock>, mailer: Arc<dyn Mailer>) -> Router`.
    - `app(config)` calls it. When `require_keys` is set, it opens `config.db_path` and uses `SystemClock` and the mailer chosen from `resend_api_key`.
    - `Mailer` is a stub trait here; Task 3 fills it in.
- **Behaviour in `quota.rs`:**
  - **Exempt paths** pass through untouched.
  - **Bearer token:**
    - Invalid or revoked → `401 {"error": "Unknown or revoked API key."}`.
    - A pending key (`activated_at = None`) → `db.activate` first.
    - Then two checks: the per-minute check, in an in-memory fixed 60-second window keyed by key id; and `db.take(email, today, tier_daily)`.
  - **No token:**
    - The client IP comes from `config.trust_proxy_header` when it's set and present. Otherwise it's `ConnectInfo<SocketAddr>`. If neither exists (in tests), it's `0.0.0.0`.
    - IPv6 addresses are masked to their /64.
    - The check is an in-memory `HashMap<(String, String), u32>` keyed by (ip, day), under a `Mutex`. Entries for past days are dropped lazily.
    - The anonymous total also goes through `db.take("anonymous", day, u32::MAX)`.
  - **Over the limit:** 429 with `Retry-After` (seconds to UTC midnight, or to the minute's end) and a JSON error.
    - Without a key: `"Free limit reached (5 requests a day without a key). Get a free API key at <signup_url>."`
    - With a key: names the daily or per-minute limit.
  - **Headers on every counted response:** `X-RateLimit-Limit` (daily), `X-RateLimit-Remaining` and `X-RateLimit-Reset`.
  - **Log line:** `log_request` adds the key prefix when there is one.
  - **Retention:** the quota layer calls `db.prune(now)` on the first counted request of each new
    UTC day. That gives daily retention with no background task.

- [ ] **Step 1: Write the failing tests in `tests/quota.rs`.**
  - Each test builds the app with `app_with(...)`, `Db::open_in_memory()`, a `FixedClock` whose `AtomicI64` the test can move, and a capturing mailer.
  - They send `/v1/chart` (Einstein) requests with an optional `x-test-ip` header, used through `trust_proxy_header = Some("x-test-ip")`.
  - Tests:
    - `keys_off_changes_nothing`: the default config; 20 requests succeed; there are no rate-limit headers; `POST /v1/keys` → 404.
    - `anonymous_gets_five_a_day`: requests 1–5 → 200 with `X-RateLimit-Remaining` running 4…0. Request 6 → 429 with `Retry-After`, and an error containing `signup_url`. Another IP → 200.
    - `health_and_options_are_free`: 10 of each from one IP, then 5 charts still succeed.
    - `free_key_daily_and_minute_limits`: config `free_per_min = 3`, `free_per_day = 5`. Requests 1–3 → 200; the 4th → 429 (per minute). Advance the clock 61 s: requests 4–5 → 200, the 6th → 429 (daily).
    - `premium_gets_its_own_limits`.
    - `bad_or_revoked_keys_are_401` (a revoked key, a random well-formed key, and garbage); these don't use up the anonymous allowance.
    - `counts_reset_at_utc_midnight`.
    - `untrusted_proxy_header_is_ignored`: build with `trust_proxy_header = None`; varying the `x-test-ip` / `CF-Connecting-IP` header still gets 429 on the 6th request.
    - `concurrent_requests_cannot_overshoot_the_quota`: a free key with 1 request left; 20 parallel requests → exactly one 200.
    - `counts_survive_a_restart`: a file-backed `Db` in a temp dir. Use 3 of 5; build a new app on the same file; 2 more pass, then 429.
- [ ] **Step 2:** Run `cargo test -p jyotish-api --test quota`. Expected: FAIL (`app_with` missing).
- [ ] **Step 3:** Implement. Run `cargo test -p jyotish-api`. Expected: everything passes, stage 1 tests included.
- [ ] **Step 4:** Commit `feat(api): quotas for keys and anonymous callers`.

### Task 3: Sign-up and email

**Files:**
- Create: `crates/jyotish-api/src/signup.rs`, `crates/jyotish-api/src/mail.rs`
- Modify: `crates/jyotish-api/src/routes.rs` (`POST /v1/keys` when keys are on), `crates/jyotish-api/Cargo.toml` (add `reqwest` with `rustls-tls` and `json`, no default features)
- Test: `crates/jyotish-api/tests/signup.rs`

**Interfaces:**
- **Produces, in `mail.rs`:**
  - `pub trait Mailer: Send + Sync { fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String>; }`
  - `ResendMailer { api_key, from }`: POST `https://api.resend.com/emails` with `{from, to: [to], subject, text}`. Called through `spawn_blocking` (reqwest blocking) or async; the builder chooses. A failure is logged without the address and doesn't change the 202.
  - `StdoutMailer`: prints the message.
  - `pub struct CaptureMailer(pub Mutex<Vec<(String, String, String)>>)` for tests.
- **Produces, in `signup.rs`:** the handler for `POST /v1/keys` with body `{"email": string, "website"?: string}`.
  - Unknown fields → 400.
  - The email-shape check (exactly one `@`, a dot in the domain, no spaces, ≤ 254 characters) fails → 400 `{"error": "That doesn't look like an email address."}`.
  - Otherwise the response is always `202 {"message": "Check your email for your API key."}`.
  - **The email is sent when** the honeypot is empty and the hashed limits are not exceeded: `signups_since(email_hash, today 00:00) < 3` and `signups_since(ip_hash, …) < 5`.
  - **The key it sends:**
    - a new address → `create_key(active: true, Free)`;
    - a known address → `create_key(active: false, Free)`, a pending key.
  - **The email body** contains: the key; `curl -H "Authorization: Bearer <key>" https://api.jyotish-rs.org/v1/health`; the docs link `https://github.com/koa137/jyotish-rs/blob/main/docs/API.md`; the tier's limits; and "Lost it? Sign up again with this address; the new key replaces the old one when you first use it."
  - Emails are normalised (trimmed and lowercased) before storage and hashing.

- [ ] **Step 1: Write the failing tests in `tests/signup.rs`.**
  - `signup_emails_a_working_key`: 202; the capture holds one message to the address; the key extracted from it works on `/v1/chart` as a free key (its rate-limit headers show 1000).
  - `pending_key_activates_and_inherits_tier_and_count`:
    - issue premium for A through `db.create_key`; use it twice;
    - sign up again for A and extract the new key;
    - the old key still works until the new key is used;
    - after one request with the new key, the old key → 401;
    - the new key's headers show the premium limit and remaining = premium − 3.
  - `signup_response_is_identical_for_new_and_known_addresses`: the status and body bytes are equal.
  - `signup_limits_and_honeypot_hold`:
    - a 4th sign-up for one address in a day → 202 and no 4th email;
    - a 6th from one IP → 202, no email;
    - a filled `website` → 202, no email.
  - `bad_signup_bodies_are_400`: not an email, an unknown field, malformed JSON.
  - `no_address_or_key_reaches_the_log`: capture the `tracing` output with a test subscriber writing to a buffer; after a sign-up and a keyed request, the buffer holds neither the address nor the raw key.
- [ ] **Step 2:** Run → FAIL. Step 3: implement → PASS (`cargo test -p jyotish-api`).
- [ ] **Step 4:** Commit `feat(api): sign-up with emailed keys`.

### Task 4: Admin tool

**Files:**
- Create: `crates/jyotish-api/src/admin.rs`
- Modify: `crates/jyotish-api/src/main.rs`: `jyotish-api admin <cmd> …` runs the admin command against `JYOTISH_DB` and exits; with no arguments it serves.

**Interfaces:**
- **Produces:** `pub fn run(db: &Db, args: &[String], now: i64) -> Result<String, String>`. It returns the text to print. Commands:
  - `issue --email <e> [--tier free|premium]`: prints the key and its limits.
  - `revoke <prefix>`
  - `set-tier <prefix> <free|premium>`
  - `list`: a table of prefix, email, tier, created (date), last used, and status (active, pending or revoked).
  - `usage [--days N]` (default 30): one row per day with anonymous, free and premium totals, and the top 5 addresses shown by key prefix.
  - `forget <email>`
- **Errors:** an unknown command or bad arguments → `Err` with a usage text.
- **Arguments** are parsed by hand. Add no dependency.

- [ ] **Step 1: Write the failing unit tests in `admin.rs`.**
  - `issue_prints_a_usable_key`: the printed key is found by `db.find` with the right tier.
  - `revoke_and_set_tier_by_prefix`
  - `list_shows_status_without_raw_keys`: the output contains no `jrs_` string longer than 12 characters.
  - `usage_totals_by_tier`
  - `forget_removes_the_address`
  - `unknown_command_prints_usage`
- [ ] **Step 2:** FAIL. Step 3: implement, and wire up `main.rs`. Step 4: `cargo test -p jyotish-api` → PASS.
- [ ] **Step 5:** Commit `feat(api): admin tool`.

### Task 5: Packaging, docs and the sign-up page draft

**Files:**
- Modify:
  - `Dockerfile`: `RUN mkdir /data && chown jyotish /data`; `VOLUME /data`; `ENV JYOTISH_DB=/data/jyotish-api.db`. Keys stay off by default.
  - `docs/API.md`: a "Keys and limits" section covering the tiers table, the `Authorization` header, the rate-limit headers, the 401/429 errors, sign-up, lost keys, self-hosting with keys off, the admin commands, the new environment variables and the privacy note.
  - `.github/workflows/check.yml`: the docker job also runs the image with `-e JYOTISH_REQUIRE_KEYS=true`. It checks that `/v1/health` → 200 and that six `/v1/cities?q=x` requests end in 429.
- Create: `site-drafts/api.html`, in the site's own style (reuse `site/style.css` through the relative path `../site/style.css` while it's a draft; stage 3 fixes the path when it moves).
  - **Copy:** one line on what the API is; the tiers table (no key 5/day, free 1,000/day, premium on request); a link to the docs.
  - **Form:** an email field and a hidden `website` honeypot, posting with `fetch` to `https://api.jyotish-rs.org/v1/keys`. It shows the 202 message or the 400 error inline.
  - **Privacy note:** "We use your address only to send your key and important notices about the API. We never share it. Email us to have it deleted."
- [ ] **Step 1:** Make the changes.
- [ ] **Step 2: Verify.**
  - Run `cargo test --workspace && cargo fmt --check`; clippy must be at 15.
  - Open `site-drafts/api.html` in a browser (or screenshot it) and check it renders in the site's style at desktop and phone widths.
- [ ] **Step 3:** Commit `feat(api): Docker volume, docs and sign-up page draft`.
