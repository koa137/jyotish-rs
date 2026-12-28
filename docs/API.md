# The jyotish-rs API

The desktop app's calculations as a JSON web API. Every endpoint runs the same code as the app
(the `jyotish-service` crate), so it gives the app's answers, matched to Jagannatha Hora, with
all of the app's options: ayanamsa, node, per-varga calculation methods, chara karaka scheme and
JHora's calculation preferences.

The API is open source under the AGPL-3.0, like the rest of jyotish-rs. Every response carries a
`Link: <https://github.com/koa137/jyotish-rs>; rel="source"` header pointing to its source.

## Running it

With Docker, from the repository root:

```sh
docker build -t jyotish-api .
docker run -p 8080:8080 jyotish-api
curl localhost:8080/v1/health
```

Or with Rust (1.90+):

```sh
JYOTISH_EPHE_PATH=desktop/src-tauri/ephe cargo run --release -p jyotish-api
```

Without `JYOTISH_EPHE_PATH` the server falls back to the built-in Moshier ephemeris, which is
less precise; the Docker image bundles the Swiss Ephemeris files and sets it.

### Settings

| Variable | Default | Meaning |
| --- | --- | --- |
| `PORT` | `8080` | Port to listen on |
| `JYOTISH_EPHE_PATH` | none (Moshier) | Directory of Swiss Ephemeris `.se1` files |
| `JYOTISH_MAX_BODY` | `65536` | Largest request body, in bytes (larger → `413`) |
| `JYOTISH_TIMEOUT_SECS` | `10` | Longest a request may take, waiting included (longer → `503`) |
| `JYOTISH_MAX_SEARCH_YEARS` | `10` | Longest ephemeris search |
| `JYOTISH_MAX_CONCURRENT` | `4` | Calculations running at once |
| `JYOTISH_MAX_QUEUE` | `32` | Requests that may wait for a slot (more → `503` with `Retry-After`) |
| `RUST_LOG` | `info` | Log level. The log has one line per request (method, path, status, time) and never a request body. |

## Keys and limits

A self-hosted server needs no keys: by default every request is answered, with only the limits
above. The hosted API at `api.jyotish-rs.org` turns keys on (`JYOTISH_REQUIRE_KEYS=true`):

| Tier | Requests |
| --- | --- |
| No key | 5 a day per IP address, to try it out |
| Free key | 1,000 a day and 60 a minute |
| Premium key | 50,000 a day and 600 a minute; $29 a month or $290 a year |
| Premium+ key | Limits agreed per customer; contact jyotishrustapp@gmail.com |

Get a free key at [jyotish-rs.org/api](https://jyotish-rs.org/api): enter your email and the key is
emailed to you. Send it with every request:

```sh
curl -H "Authorization: Bearer jrs_…" https://api.jyotish-rs.org/v1/health
```

- Days are UTC. `GET /v1/health`, `GET /v1/options` and sign-up are never counted.
- Counted responses carry `X-RateLimit-Limit` (the daily limit), `X-RateLimit-Remaining` and
  `X-RateLimit-Reset` (seconds until 00:00 UTC).
- Over a limit: `429` with `Retry-After`. An unknown or revoked key: `401`.
- Lost your key? Sign up again with the same address. The new key replaces the old one (keeping its
  tier and the day's count) the first time you use it, so someone else typing your address can't
  break your working key.
- Sign-up: `POST /v1/keys` with `{"email": "..."}` always answers `202` ("check your email"), so it
  never reveals who has signed up. At most 3 key emails per address and 5 sign-ups per IP a day.

**Premium.** Buy it on [jyotish-rs.org/api](https://jyotish-rs.org/api): checkout is Stripe's,
with the email address of your key (if you have none yet, a premium key is created and emailed).
When the payment goes through, your key moves to the premium limits; cancel or change your card in
Stripe's customer portal (linked from the page and the emails), and when the subscription ends the
key goes back to the free limits. A card that's failing keeps premium while Stripe retries it.
Premium+ is arranged by email and isn't affected by subscriptions.

**Privacy.** Keys are stored only as SHA-256 hashes. Email addresses are used only to send keys and
important notices about the API, are never shared, and are never logged; sign-up limits use hashed
IPs and addresses kept for two days, and the no-key allowance counts IPs in memory only. To have an
address deleted, email jyotishrustapp@gmail.com.

### Running it with keys

| Variable | Default | Meaning |
| --- | --- | --- |
| `JYOTISH_REQUIRE_KEYS` | `false` | Require keys and enforce the limits |
| `JYOTISH_DB` | `jyotish-api.db` (`/data/jyotish-api.db` in Docker) | The key database (SQLite) |
| `JYOTISH_ANON_PER_DAY` | `5` | Requests a day without a key |
| `JYOTISH_FREE_PER_DAY`, `JYOTISH_FREE_PER_MIN` | `1000`, `60` | Free key limits |
| `JYOTISH_PREMIUM_PER_DAY`, `JYOTISH_PREMIUM_PER_MIN` | `50000`, `600` | Premium key limits |
| `JYOTISH_TRUST_PROXY_HEADER` | none | Header with the real client IP, e.g. `CF-Connecting-IP` behind Cloudflare. Only set it behind a proxy that sets it; otherwise clients could forge it. |
| `RESEND_API_KEY` | none | [Resend](https://resend.com) key for sending key emails; without it they're printed to stdout |
| `JYOTISH_EMAIL_FROM` | `jyotish-rs API <api@jyotish-rs.org>` | The From address of key emails |
| `JYOTISH_SIGNUP_URL` | `https://jyotish-rs.org/api` | Where the no-key limit message sends people |
| `STRIPE_WEBHOOK_SECRET` | none | Stripe's webhook signing secret. With it, `POST /v1/billing/stripe` receives `checkout.session.completed`, `customer.subscription.updated` and `customer.subscription.deleted`; no Stripe secret key is ever needed |
| `JYOTISH_BILLING_PORTAL_URL` | none | Stripe's customer-portal login link, put in billing emails |

In Docker, keep the database on a volume: `docker run -v jyotish-data:/data -e JYOTISH_REQUIRE_KEYS=true …`.

Manage keys with the same program (it uses `JYOTISH_DB`):

| Command | Does |
| --- | --- |
| `jyotish-api admin issue --email <address> [--tier premium\|premium+ --per-day N --per-min M]` | Create a key and print it (shown only then); premium+ takes its own limits |
| `jyotish-api admin revoke <prefix>` | Revoke a key (by the 12-character prefix `admin list` shows) |
| `jyotish-api admin set-tier <prefix> <tier> [--per-day N --per-min M]` | Change a key's tier (premium+ needs its limits; other tiers clear them) |
| `jyotish-api admin set-limits <prefix> <per-day> <per-min>` | Change a premium+ key's limits |
| `jyotish-api admin list` | Every key: prefix, address, tier, created, last used, status |
| `jyotish-api admin usage [--days N]` | Requests per day: without a key, free, premium, premium+, and the busiest keys |
| `jyotish-api admin forget <address>` | Delete an address's keys, usage and subscription records (also delete the customer in Stripe's dashboard) |

## Requests

Calculations are `POST` with a JSON body. Most take a `birth` object:

```json
{
  "year": 1879, "month": 3, "day": 14, "hour": 11, "minute": 30, "second": 0,
  "timezone": "Europe/Berlin", "latitude": 48.3984, "longitude": 9.9916
}
```

| Field | Required | Meaning |
| --- | --- | --- |
| `year`, `month`, `day`, `hour`, `minute` | yes | Local date and time of birth |
| `second` | no (0) | |
| `timezone` | yes | An IANA zone (`Asia/Kolkata`) or a fixed offset (`+05:30`, `UTC-4`). Historical time zones and daylight saving come from the IANA database. |
| `latitude`, `longitude` | yes | Degrees; north and east positive |
| `ayanamsa` | no (`Lahiri`) | One of `/v1/options` → `ayanamsas` (`Tropical` for the tropical zodiac) |
| `node` | no (`Mean`) | `Mean`, `True`, or `Custom:<0-1000>` (per mille of the way from mean to true) |
| `varga_methods` | no | Varga code → method number, e.g. `{"D9": 1, "D10": 2}`; see `/v1/options` → `vargaMethods` |
| `karaka_scheme` | no (`8`) | Chara karakas: `8`, `7`, `2` (seven, PK merged with MK) or `3` (Parasara's mixed 7/8) |
| `calc` | no | JHora's calculation preferences, key → value; see `/v1/options` → `calcPrefs` |
| `calendar` | no (`Gregorian`) | `Gregorian` or `Julian` |
| `sex` | no | `Male` or `Female`; only Raman's sex-specific yogas use it |

Requests are checked strictly: an unknown field or option value, in `birth` or in any nested object
(`at`, `opts`, `overrides`, `grahaOptions`), is a `400` that names it, so a typo never silently
changes the result. Years must be within −3000 to 3000, and `annualDays` between 1 and 1000.

### Example

```sh
curl -X POST localhost:8080/v1/chart -H 'content-type: application/json' -d '{
  "birth": { "year": 1879, "month": 3, "day": 14, "hour": 11, "minute": 30,
             "timezone": "Europe/Berlin", "latitude": 48.3984, "longitude": 9.9916 }
}'
```

The response (trimmed) has the lagna, every graha, the vargas, the Vimshottari mahadashas and the
panchanga:

```json
{
  "ascendant": 76.65485928376665,
  "ayanamsa": 22.174240083446158,
  "ayanamsaName": "Lahiri (Chitrapaksha)",
  "planets": { "Sun": { "position": 331.329914304481, "isRetrograde": false }, "...": {} },
  "panchanga": { "tithi": "Krishna Saptami", "vara": "Friday", "varaLord": "Venus",
                 "nakshatra": "Jyeshtha", "pada": 2, "yoga": "Siddhi", "karana": "Bava",
                 "sunrise": "06:35", "sunset": "18:11" },
  "grahas": ["..."], "lagna": {}, "vargas": ["..."], "dashas": ["..."], "jdUt": "..."
}
```

Longitudes are sidereal degrees (0 = 0° Aries) unless `ayanamsa` is `Tropical`.

## Endpoints

| Endpoint | Body | Returns |
| --- | --- | --- |
| `GET /v1/health` | | Status, version and source URL |
| `GET /v1/options` | | Every option: ayanamsas, nodes, karaka schemes, calendars, `calcPrefs` (with choices and defaults), varga methods, dashas, rasi dashas, nakshatras, deity vargas |
| `GET /v1/cities?q=&limit=` | | Offline city search (GeoNames), up to 50 results, with coordinates and time zone |
| `POST /v1/chart` | `birth` | The chart: grahas, lagna, every varga, Vimshottari, panchanga |
| `POST /v1/chart/mixed` | `birth`, `base`, `sub` | A mixed chart, e.g. the D10 of the D9 |
| `POST /v1/transit` | `natal`, `at` | Transits at `at` (date, time, `timezone`, `latitude`, `longitude`) against the natal chart |
| `POST /v1/progression` | `birth`, `at`, `opts` | A progressed chart (`opts.kind`, `varga`, `dasha`, `seedBody`) |
| `POST /v1/lagna-transit` | `birth`, `varga`, `base`? | When the (divisional) lagna last changed sign and next will |
| `POST /v1/tithi-pravesha` | `birth`, `year` | The Tithi Pravesha chart for that year |
| `POST /v1/tajaka` | `birth`, `year`, `opts`?, `month`? | The Tajaka annual chart, or with `month` 1–11 that year's monthly chart (`opts`: `motion` exact/mean, `solarYear` tropical/sidereal, `muntha` varga/rasi) |
| `POST /v1/dasha` | `birth`, `dasha`, `opts` | A nakshatra or graha dasha's mahadashas (`dasha` from `/v1/options`) |
| `POST /v1/dasha/expand` | `birth`, `dasha`, `opts`, `spanStart`, `spanEnd`, `lord` | One period's sub-periods (from a row of `/v1/dasha`); periods under a day aren't divided |
| `POST /v1/dasha/conditional` | `birth`, `varga`, `houseRule`? | Which conditional dashas apply, with the checks |
| `POST /v1/rasi-dasha` | `birth`, `system`, `annualDays`?, `overrides`?, `varga`?, `grahaOptions`? | A rasi dasha (Narayana, Chara, …) |
| `POST /v1/rasi-dasha/strengths` | `birth`, `system`, `varga`? | The sign strengths a rasi dasha uses |
| `POST /v1/patyayini` | `birth`, `annualDays`? | Patyayini dasha |
| `POST /v1/shadbala` | `birth` | Shadbala, bhava bala, vimsopaka, vaiseshikamsa |
| `POST /v1/yogas` | `birth`, `varga`?, `houses`? | Yogas present: JHora's and B.V. Raman's, in any varga. `houses`: `rasi` (default), `chalit`, or `both`; each yoga's `houses` lists which it holds in |
| `POST /v1/bhava-chalit` | `birth`, `varga` | Bhava chalit houses |
| `POST /v1/chakras` | `birth` | Sarvatobhadra, Kota, Kalachakra and the other chakras |
| `POST /v1/graha-details` | `birth` | Avasthas, mrityu bhagas, drekkana natures, taras … |
| `POST /v1/pushkara` | `birth`, `varga`? | Pushkara bhagas and navamsas, with occupants |
| `POST /v1/deities` | `birth`, `varga`? | Each body's presiding deity in each deity varga (or one) |
| `POST /v1/node-span` | `birth` | Rahu under the mean and the true node |
| `POST /v1/ephemeris-search` | `body`, `kind`, `target`, `startDate`, `endDate`, `ayanamsa`, `node`, `calc`?, `latitude`?, `longitude`? | When a body is in a sign or nakshatra (at most 10 years per search) |
| `POST /v1/dst-check` | `timezone`, `year`, `month`, `day`, `hour`, `minute`, `second`?, `calendar`? | Whether that local time falls in a DST change |

`?` marks optional fields. Field names and response shapes are those the desktop app uses; they
are the `/v1` contract and won't change incompatibly within `/v1`.

## Errors

Errors are JSON: `{"error": "<message>"}`.

| Status | When |
| --- | --- |
| `400` | Malformed JSON, an unknown field or option, an impossible date or time, a date outside about 3000 BC–3000 AD |
| `401` | An unknown or revoked API key (when keys are on) |
| `404` | No such endpoint |
| `405` | Wrong method (calculations are `POST`) |
| `413` | Body too large |
| `429` | Over the daily or per-minute limit (when keys are on), with `Retry-After` |
| `500` | An internal error in a calculation (logged; the server keeps running) |
| `503` | Busy (with `Retry-After`) or the calculation took longer than the timeout |

## Performance

Median calculation times on Einstein's chart, one Apple-silicon core, release build with the Swiss
Ephemeris files (`cargo run --release -p jyotish-api --example bench`). HTTP and JSON add a little
on top. The Swiss Ephemeris is single-threaded behind a lock, so these are also the per-request
costs under load.

| Endpoint | Median time |
| --- | --- |
| `/v1/chart` | 2.16 ms |
| `/v1/chart/mixed` | 0.03 ms |
| `/v1/transit` | 0.08 ms |
| `/v1/progression` | 1.56 ms |
| `/v1/lagna-transit` | 0.36 ms |
| `/v1/tithi-pravesha` | 1.81 ms |
| `/v1/tajaka` | 1.33 ms |
| `/v1/dasha` | 0.27 ms |
| `/v1/dasha/expand` | 0.26 ms |
| `/v1/dasha/conditional` | 0.02 ms |
| `/v1/rasi-dasha` | 0.02 ms |
| `/v1/rasi-dasha/strengths` | 0.01 ms |
| `/v1/patyayini` | 0.02 ms |
| `/v1/shadbala` | 0.14 ms |
| `/v1/yogas` | 0.36 ms |
| `/v1/bhava-chalit` | 0.02 ms |
| `/v1/chakras` | 0.09 ms |
| `/v1/graha-details` | 0.01 ms |
| `/v1/pushkara` | 0.02 ms |
| `/v1/node-span` | 0.00 ms |
| `/v1/deities` | 0.03 ms |
| `/v1/ephemeris-search` (1 year, Moon) | 3.31 ms |
| `/v1/ephemeris-search` (10 years, Moon) | 33.23 ms |

Even the heaviest request is far inside the 10-second timeout, so a small two-core server can
answer hundreds of chart requests a second.

## Data and credits

Planetary positions come from the [Swiss Ephemeris](https://www.astro.com/swisseph/) © Astrodienst
AG, used under the AGPL. City search uses [GeoNames](https://www.geonames.org/) data, licensed
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
