# jyotish-rs API, stage 2: keys and quotas — design

Builds on `docs/superpowers/specs/2026-12-21-public-api-design.md` (stage 1, merged in PR #190).

## Intent

Before the API is hosted publicly (stage 3), it must know who is calling and how much. The user
wants to test whether there is interest, cheaply. Sign-ups by email measure that interest, and
they let the user reach API users about changes. Volume-only tiers were decided in stage 1: every
endpoint is in every tier, and tiers differ only in how much.

## Decisions (the user's)

- **No key:** a small allowance for trying it out, "maybe 5 limited queries".
- **Free tier:** sign up with an email address, and the key is emailed.
- **Premium:** higher limits. Billing is stage 3; until then the user issues premium keys by hand.
- **Approach A:** everything lives inside the existing `jyotish-api` server, with SQLite storage and
  a transactional email service. The alternatives were rejected:
  - a hosted key service (Unkey): a network call on every request, another account, and we'd
    still build the sign-up and email;
  - a gateway in front (Cloudflare Workers / Zuplo): two platforms to deploy and debug.

## My calls (proposed in conversation, not objected to; the user can still change them)

- **No-key allowance:** 5 requests per UTC day per client IP, on any endpoint.
- **Free key:** 1,000 requests per UTC day and 60 per minute.
- **Premium key:** 50,000 per day and 600 per minute.
- **All numbers are environment variables**, so changing them needs no code.
- **Receiving the key verifies the address**, so there's no separate confirmation step.

## Behaviour

### Who is calling

- **With a key:** `Authorization: Bearer <key>` identifies the caller.
- **An invalid or revoked key** gets `401` with `{"error": ...}`. It does *not* fall back to the
  no-key allowance; a typo'd key should be noticed.
- **Without a key:** the caller is the client IP.
  - Behind Cloudflare it is read from `CF-Connecting-IP`, but only when
    `JYOTISH_TRUST_PROXY_HEADER=CF-Connecting-IP` (or another header name) is set. Otherwise it is
    the socket's peer address, so a self-hosted server can't be fooled by a forged header.
  - IPv6 addresses are grouped by /64.
- **Not counted:** `GET /v1/health`, `GET /v1/options` and `POST /v1/keys`. Everything else
  counts, `GET /v1/cities` included.

### Limits and responses

- **Where the check runs:** before the request is parsed or calculated, so refused requests cost
  almost nothing.
- **What counts:** a request that is let through counts, even if it then fails validation (400).
  Refused requests (401/429) don't count.
- **Every counted response carries:**
  - `X-RateLimit-Limit`, the daily limit;
  - `X-RateLimit-Remaining`, what's left today;
  - `X-RateLimit-Reset`, seconds until the next UTC midnight.
- **Over the limit:**
  - `429` with `Retry-After`, and a JSON error.
  - Without a key, the error says to sign up at `https://jyotish-rs.org/api` for a free key.
  - With a key, it says the daily or per-minute limit and when it resets.
- **Per-minute limits** are enforced only for keys (a sliding or fixed one-minute window; the
  builder chooses).

### Keys

- **Format:** `jrs_` followed by 32 random characters (URL-safe base62) from a cryptographic RNG.
- **Storage:** only a SHA-256 hash of each key is stored, plus a display prefix: `jrs_` and the next
  8 characters, 12 in all *(my call)*. Admin commands that take a prefix refuse an ambiguous one and
  list the matches.
- **One active key per email address** *(my call)*. Quotas count **per address**, not per key, so a
  new key doesn't reset the day's count.
- **Each key has:** an id, the hash, the prefix, the email, the tier (`free` / `premium`),
  `created_at`, `activated_at` and `revoked_at`.
- **Never logged:** keys, email addresses and request bodies never appear in logs or output (the
  per-request log line may show a key's display prefix). Email addresses are stored readably only in
  the `keys` table, because sending keys, `admin list` and `admin forget` need them.

### Sign-up: `POST /v1/keys` with `{"email": "..."}`

- **Response:** always `202` with "Check your email", whether or not the address is already
  registered, so the endpoint doesn't reveal who has signed up.
- **What happens:** a free key is created and emailed; a new address's first key is active at once.
- **An address that already has a key:** a new key is emailed, *pending*. It becomes active on its
  first use, which revokes that address's previous key, and it **takes the previous key's tier**,
  so a premium customer recovering a lost key stays premium *(my call)*. So "I lost my key" is just
  signing up again, and someone typing your address can't break your working key; they'd only send you a
  spare one.
- **Abuse guards:**
  - at most 3 sign-up emails per address per day and 5 sign-ups per IP per day (more gets the
    same 202, and no email);
  - a basic email-shape check (400 if it clearly isn't an address);
  - a hidden honeypot field `website` that must be empty.
- **Email delivery:**
  - The message is plain text: the key, a one-line curl example, a link to the docs, the limits,
    and how to get a new key.
  - It's sent through [Resend](https://resend.com)'s HTTP API using `RESEND_API_KEY`, from
    `JYOTISH_EMAIL_FROM` (e.g. `jyotish-rs API <api@jyotish-rs.org>`).
  - Sending from jyotish-rs.org needs DNS records the user adds when hosting (stage 3).
  - Without `RESEND_API_KEY`, the server prints the email to stdout, for development and
    self-hosting. This is the only place a key appears in output.

### Admin tool

Subcommands of the same binary, working on the same database:

| Command | Does |
| --- | --- |
| `jyotish-api admin issue --email <e> [--tier premium]` | Create an active key and print it (for premium customers or testing); the address's existing key is revoked |
| `jyotish-api admin revoke <prefix>` | Revoke a key |
| `jyotish-api admin set-tier <prefix> <free\|premium>` | Upgrade or downgrade a key |
| `jyotish-api admin list` | Keys: prefix, email, tier, created, last day used, revoked |
| `jyotish-api admin usage [--days 30]` | Requests per day: per tier and anonymous totals, plus the top keys; the interest signal |
| `jyotish-api admin forget <email>` | Delete an address and its keys (a deletion request) |

### Storage

- **SQLite** at `JYOTISH_DB` (default `jyotish-api.db` in the working directory; the Docker image
  uses `/data/jyotish-api.db` on a volume), in WAL mode.
- **Tables:** `keys`, `usage` (email address or anonymous, UTC day, count) and `signups` (for the
  sign-up limits). `signups` stores SHA-256 hashes of the IP and the address with the time, never
  the raw values *(my call)*.
- **Anonymous daily counts are per IP and kept in memory.** Persisting them would mean storing
  IPs; only the anonymous daily total goes in `usage`.
- **Address daily counts are persisted,** so a restart doesn't reset them.
- **Retention:** `usage` rows older than 400 days and `signups` rows older than 2 days are
  deleted daily. `admin forget` also deletes the address's `usage` rows.

### Keys on or off

- **`JYOTISH_REQUIRE_KEYS=true`** turns all of this on for the hosted server.
- **The default is off:** a self-hoster's `docker run` serves everything with no keys, no
  database and no limits beyond stage 1's. With keys off, `/v1/keys` answers 404.

### Sign-up page

- **Where:** `site/api.html`, served at `jyotish-rs.org/api` — but until stage 3 it lives at
  `site-drafts/api.html`, outside `site/`, so a routine site deploy can't publish a form that posts
  to an API that doesn't exist yet. Stage 3 moves it in *(my call)*.
- **What it has:**
  - one sentence on what the API is;
  - the tiers and their limits;
  - an email form (with the honeypot) that posts to `https://api.jyotish-rs.org/v1/keys` and
    shows the 202 message;
  - a link to the docs;
  - a short privacy note: the address is used only to send keys and important API notices; it
    can be deleted on request; it's never shared.
- **When it goes live:** built in stage 2 but **deployed in stage 3**, when the API is hosted.
- **Look:** follows the existing site's style. Public copy may call it open source (the repo went
  public on 2026-12-21).

## Tests

- **Limits:** the no-key allowance (5 → the 6th is a 429 naming the sign-up page; another IP
  still gets 5); the free key's daily and per-minute limits; premium's higher limits; the headers.
- **Bad keys:** an invalid or revoked key → 401.
- **Not counted:** health and options are never counted; refused requests don't count.
- **Sign-up:**
  - it creates a key and "sends" it (through a test mailer that captures the message);
  - a repeat sign-up sends a pending key that activates on first use and revokes the old one;
  - the abuse limits and honeypot hold, and the 202 is identical either way.
- **Admin:** issue, revoke, set-tier and forget work; usage shows the counts.
- **Keys off:** no auth, no counting, `/v1/keys` is a 404.
- **Proxy header:** trusted only when configured.
- **Restarts:** counts survive a restart (address daily usage); a new key doesn't reset the count.

## Non-goals

- Billing and payments (stage 3), a user dashboard, passwords or accounts, OAuth.
- Per-endpoint pricing or weighting: every request counts as 1.
- Hosting and DNS (stage 3).

## Anti-goals

- Storing keys in plain text, or logging keys or email addresses.
- A self-hoster needing keys or a database just to run it.
- A sign-up endpoint that reveals whether an address is registered, or lets a stranger break
  someone's working key.

## Left to the builder

- **Rate-limit structure:** the in-memory structures and the per-minute window.
- **Crates and layout:** the SQLite crate (`rusqlite` with `bundled` suggested), the RNG and hash
  crates, and the module layout.
- **Email wording,** within the content listed above.
