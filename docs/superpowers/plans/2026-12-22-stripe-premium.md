# Stripe billing for premium: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Stripe subscriptions upgrade and downgrade API keys automatically, through a verified webhook.

**Architecture:**
- `billing.rs` verifies Stripe's signature and applies events to the key store.
- New `subscriptions` and `stripe_events` tables live in `db.rs`.
- The `POST /v1/billing/stripe` route exists only when keys are on and `STRIPE_WEBHOOK_SECRET` is set.
- Emails go through the existing `Mailer`.
- The sign-up page gets the Payment Link buttons.

**Tech Stack:** axum, rusqlite, `hmac` 0.12 + the existing `sha2`, and `subtle` for constant-time comparison.

**Spec:** `docs/superpowers/specs/2026-12-22-stripe-premium-design.md`

## Global Constraints

- **No Stripe API calls.** Only `STRIPE_WEBHOOK_SECRET` is used, never a Stripe secret key.
- **Signature check:** `Stripe-Signature: t=<unix>,v1=<hex>[,v1=…]`.
  - Compute HMAC-SHA256(secret, `"{t}.{raw body}"`); any matching `v1`, compared in constant time.
  - |now − t| ≤ 300 s.
  - Failure → `400 {"error": …}`.
- **Endpoint present only when available.** With keys off or no secret → `404`. Exempt from quotas.
- **Event dispatch:**
  - `checkout.session.completed` (mode `subscription`) → premium.
  - `customer.subscription.updated`:
    - `active` or `trialing` → premium;
    - `canceled`, `unpaid` or `incomplete_expired` → free;
    - `past_due` → no change.
  - `customer.subscription.deleted` → free.
  - Others → 200, ignored.
- **Premium+ is never changed** by billing.
- **Repeated events are no-ops:** an event id already in `stripe_events` → 200, nothing else.
- **Emails are normalised** (trimmed, lowercased). They are never logged, and neither are keys.
- **Config:** `STRIPE_WEBHOOK_SECRET` and `JYOTISH_BILLING_PORTAL_URL` (default empty; mentioned in emails only when set).
- **Before committing:** `cargo fmt`. Clippy stays at the baseline of 15.

## Review Focus

1. **Events out of order.** A `subscription.updated` (`active`) that arrives *after* `subscription.deleted` for the same subscription must not re-upgrade. Store each event's `created` time and ignore events older than the stored `updated_at`. → Task 2 test `stale_events_do_not_undo_newer_ones`.
2. **Checkout email in a different case or with spaces** from the key's address (`" A@Example.com"`) must still match that key. → Task 2 test `checkout_matches_the_key_case_insensitively`.
3. **A webhook body modified after signing** (same header, one byte changed) → 400, nothing applied. → Task 1 test `tampered_body_is_rejected`.
4. **A header with several `v1` signatures** (Stripe rolls secrets) is accepted when any of them matches. → Task 1 test `any_v1_signature_may_match`.
5. **A one-off payment** (`checkout.session.completed` with mode `payment`) or a session with no email → 200 and no change. → Task 2 test `non_subscription_checkouts_are_ignored`.

---

### Task 1: Signature verification and billing tables

**Files:**
- Create: `crates/jyotish-api/src/billing.rs` (`pub mod billing;` in `lib.rs`)
- Modify: `crates/jyotish-api/src/db.rs` (tables and methods), `crates/jyotish-api/Cargo.toml` (`hmac = "0.12"`, `subtle = "2"`)

**Interfaces:**
- **Produces, in `billing.rs`:**
  - `pub fn verify(secret: &str, header: &str, body: &[u8], now: i64) -> Result<(), String>`
  - `pub fn sign(secret: &str, t: i64, body: &[u8]) -> String` (the `v1` hex; used by the tests)
- **Produces, in `db.rs`:**
  - `pub fn record_event(&self, id: &str, now: i64) -> Result<bool, String>`: true if the event is new.
  - `pub fn upsert_subscription(&self, sub_id: &str, customer_id: &str, email: &str, status: &str, at: i64) -> Result<bool, String>`: false if the stored row is newer than `at`, in which case nothing is written.
  - `pub fn subscription(&self, sub_id: &str) -> Result<Option<(String /*email*/, String /*status*/, i64)>, String>`
  - `forget` also deletes the address's `subscriptions` rows.
  - `prune` also drops `stripe_events` rows older than 30 days.

- [ ] **Step 1: Write the failing unit tests** in `billing.rs` and `db.rs`.
  - `a_valid_signature_is_accepted`
  - `tampered_body_is_rejected`
  - `any_v1_signature_may_match`
  - `stale_or_future_timestamps_are_rejected`: `now − t = 301`, and `t − now = 301`.
  - `missing_or_malformed_headers_are_rejected`: an empty header, no `t=`, and non-hex `v1`.
  - `events_are_recorded_once`
  - `older_subscription_updates_are_ignored`
  - `forget_also_drops_subscriptions`
- [ ] **Step 2:** Run `cargo test -p jyotish-api billing:: db::` → FAIL.
- [ ] **Step 3:** Implement. → PASS. Then `cargo test -p jyotish-api` → all pass.
- [ ] **Step 4:** Commit `feat(api): Stripe signature check and billing tables`.

### Task 2: The webhook

**Files:**
- Modify: `billing.rs` (the handler), `routes.rs` (route), `quota.rs` (exempt `/v1/billing/stripe`), `lib.rs` (Config: `stripe_webhook_secret: Option<String>`, `billing_portal_url: String`, from env)
- Test: `crates/jyotish-api/tests/billing.rs`

**Interfaces:**
- **Consumes:** Task 1.
- **Produces:**
  - A route `POST /v1/billing/stripe`.
  - `pub fn apply(keys: &Keys, config: &Config, event: &serde_json::Value, now: i64) -> Result<(), String>`, whose effects are:
    - **To premium:**
      - The address's active key, unless it's premium+, is set to `Tier::Premium` and emailed "now premium" with the prefix.
      - With no active key, `create_key(email, Premium, true)` is used, and the new key is emailed.
    - **To free:**
      - An active premium key is set to `Tier::Free` and emailed "back on the free limits".
      - Premium+ and free keys are left alone, with no email.
  - The handler reads the raw body, then `verify`, then `record_event` (a duplicate → 200), then parses and calls `apply` in `spawn_blocking`.
  - It answers `200 {"received": true}`. An `apply` error is logged by event id and still answers 200, so Stripe doesn't retry forever on bad data.

- [ ] **Step 1: Write the failing tests** in `tests/billing.rs`.
  - Each test builds the keyed app with `stripe_webhook_secret = Some("whsec_test")`. Event JSON is built with `json!` and signed with `billing::sign`.
  - Tests:
    - `no_secret_no_endpoint` (404)
    - `bad_signature_is_400`
    - `checkout_upgrades_an_existing_key`: the key's headers show the 50,000 limit; the email has the prefix and no full key.
    - `checkout_for_a_new_address_emails_a_premium_key`: the key from the email works at premium limits.
    - `checkout_matches_the_key_case_insensitively`
    - `cancel_unpaid_and_deleted_downgrade`
    - `past_due_changes_nothing`
    - `reactivation_upgrades_again`
    - `premium_plus_is_never_changed`
    - `duplicate_events_are_ignored`: the second delivery sends no second email.
    - `stale_events_do_not_undo_newer_ones`
    - `non_subscription_checkouts_are_ignored`
    - `unknown_subscription_is_a_quiet_200`
    - `the_webhook_isnt_counted`: 10 deliveries from one IP, then 5 anonymous charts still succeed.
- [ ] **Step 2:** FAIL. **Step 3:** implement. **Step 4:** `cargo test -p jyotish-api` → PASS.
- [ ] **Step 5:** Commit `feat(api): Stripe webhook upgrades and downgrades keys`.

### Task 3: Page, docs, config

**Files:**
- Modify: `site/api.html`, `docs/API.md`, `fly.toml` (comment listing the new secret)

- [ ] **Step 1: The page.** In the tiers card, the Premium row reads "$29 a month or $290 a year".
  - Under the form, add two buttons: "Premium · $29/month" and "Premium · $290/year". They link to the `PAYMENT_LINK_MONTHLY` and `PAYMENT_LINK_YEARLY` constants in the page script, which start empty; while a constant is empty, its button is hidden.
  - Clicking a button opens the link, with `?prefilled_email=` taken from the email field when that field is filled.
  - A "Manage your subscription" link uses a `PORTAL_URL` constant, hidden while empty.
  - When the page URL has `?premium=1`, show "Thanks! Your key is now premium; check your email."
  - Check the page at desktop and phone widths, as before.
- [ ] **Step 2: Docs.** In `docs/API.md`'s keys section, cover:
  - premium pricing;
  - how buying, cancelling and the portal work;
  - the webhook and its two settings;
  - that deleting someone's data also means deleting their Stripe customer in Stripe.
- [ ] **Step 3:** `cargo test --workspace`, then `cargo fmt --check`, then clippy at 15. Commit `feat: premium checkout on the sign-up page, billing docs`.
