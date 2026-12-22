# Premium+ tier (custom limits) — short design

**Intent (the user's):** a premium+ tier whose request limits are negotiated per customer, at a
negotiated price.

**Approaches considered:**
- **Limits stored on the key (chosen):** each customer can have their own numbers.
- **A fixed third tier from environment variables:** rejected, because it can't differ between
  customers.
- **Prices stored in the API:** rejected, because billing stays outside the API, as for premium.

**Design (approved in conversation):**
- **Tier and storage:** a tier `premium+`. Its daily and per-minute limits are stored on the key,
  in new nullable `per_day` / `per_min` columns, added by a migration on open. Existing keys and
  their usage are untouched.
- **Admin commands:**
  - `admin issue --email <e> --tier premium+ --per-day N --per-min M`. For premium+ both limits
    are required; for the other tiers they're refused.
  - `admin set-limits <prefix> <per-day> <per-min>` changes a premium+ key's limits.
  - `admin set-tier <prefix> premium+ --per-day N --per-min M` moves a key to premium+ and needs
    the limits. Moving a key to `free` or `premium` clears its limits.
- **Replacement keys:** a replacement key (signing up again) inherits the tier and the custom
  limits, and its email states those limits.
- **Admin output:** `admin list` shows each key's limits; `admin usage` gains a premium+ column.
- **Quotas:** use the key's own limits. If a premium+ key somehow has none, it falls back to the
  premium limits.
- **Public copy:** the docs and the sign-up page gain a row, "Premium+ · custom limits · contact
  us".

**Non-goals:** prices, invoices and billing.
