# Stripe billing for premium — design

## Intent

People can buy premium themselves and are upgraded automatically. The user then stops issuing
premium keys by hand. Premium+ stays negotiated and is handled by hand.

## Decisions (the user's)

- **Price:** $29 a month, or $290 a year.
- **Approach A:** Stripe Payment Links and Stripe's no-code customer portal, plus one webhook
  endpoint on the API. The alternatives were rejected:
  - our own checkout and portal endpoints: much more code, only to avoid email mismatches, and a
    clear email covers those;
  - manual invoicing: the user wants to stop upgrading people by hand.

## How it works

### Buying

- **Payment Links:** the user creates two in the Stripe dashboard, monthly and yearly. Each
  collects the email address. After payment it redirects to `https://jyotish-rs.org/api?premium=1`.
- **The sign-up page:** gains "Go premium" buttons, $29/month and $290/year. Each button opens its
  Payment Link with `?prefilled_email=` taken from the page's email field, when one has been typed.
- **Cancelling and card changes:** handled in Stripe's customer portal, through its no-code login
  link (the customer gets an emailed link). The page links to it.

### The webhook: `POST /v1/billing/stripe`

- **Verification:** the `Stripe-Signature` header is checked against `STRIPE_WEBHOOK_SECRET`:
  - HMAC-SHA256 of `"{t}.{raw body}"`, with any `v1` signature matching, compared in constant time;
  - the timestamp must be within 5 minutes.

  A bad or missing signature gets `400`. Without the secret, or with keys off, the endpoint
  answers `404`. It is never counted against a quota.
- **Repeats:** each event id is recorded, and a repeated event answers `200` and does nothing.
  Stripe retries and can deliver an event more than once.
- **Events and what they do:**

  | Event | Effect |
  | --- | --- |
  | `checkout.session.completed` (mode `subscription`) | Record the subscription (`customer_details.email`, normalised, with the customer and subscription ids). The address's key becomes premium. If the address has no active key, a premium key is created and emailed. Otherwise the email says the existing key is now premium (we can't resend it; only its hash is stored). |
  | `customer.subscription.updated` | The status is stored. `active` / `trialing` keeps or restores premium. `canceled`, `unpaid` or `incomplete_expired` puts the key back to free. `past_due` changes nothing, because Stripe is still retrying. |
  | `customer.subscription.deleted` | The key goes back to free, with a short email saying so. |

- **The address is found** from the stored subscription id (or customer id). An event for an
  unknown subscription is logged by id and answered `200`.
- **Premium+ is never changed by the webhook.** A premium+ customer's negotiated deal wins. The
  event is logged and nothing else happens.
- **Other event types** answer `200` and are ignored.
- **No Stripe API calls are made.** Everything comes from the event payload, so only the webhook
  signing secret is needed, not a Stripe secret key.

### Storage

- **`subscriptions`:** `subscription_id` (primary key), `customer_id`, `email`, `status`,
  `updated_at`.
- **`stripe_events`:** `event_id` (primary key) and `received_at`. Rows older than 30 days are
  pruned.
- **`admin forget <address>`** also deletes the address's subscription rows. The Stripe customer
  itself is deleted in Stripe's dashboard; the docs say so.

### Emails

All plain text, sent through the existing mailer:

- **Upgraded, new key:** the key, the premium limits, and how to manage the subscription (the
  portal link).
- **Upgraded, existing key:** "your key jrs_XXXXXXXX… is now premium", the limits, and the portal
  link.
- **Downgraded:** the key is back on the free limits, and how to resubscribe.

### Configuration

| Setting | Meaning |
| --- | --- |
| `STRIPE_WEBHOOK_SECRET` | The webhook signing secret. Set by the user as a Fly secret. |
| `JYOTISH_BILLING_PORTAL_URL` | The no-code portal login link, used in the emails and on the page. |

## Tests

- **Signatures:** a valid one is accepted; bad, missing or stale ones get 400.
- **Endpoint off:** with no secret it's a 404.
- **Checkout completed:**
  - a known address's key becomes premium, and the email doesn't contain a key;
  - an unknown address gets a new premium key by email, and the key works at premium limits.
- **Subscription changes:**
  - `canceled`, `unpaid` and `deleted` downgrade to free;
  - `past_due` changes nothing;
  - `active` again upgrades;
  - premium+ is untouched.
- **Repeats and stray events:** a repeated event id is a no-op; an unknown subscription is a 200
  no-op.
- **Exemption:** the endpoint isn't counted against any quota.

## The user's part (walked through when building)

1. Stripe account and business details.
2. Two Prices on a "jyotish-rs API Premium" product.
3. Two Payment Links: collect the email, redirect after payment.
4. The customer portal, with its no-code login link enabled.
5. A webhook endpoint `https://api.jyotish-rs.org/v1/billing/stripe` for the three events, with
   its signing secret set as a Fly secret.
6. Optionally, Stripe Tax.
7. A test-mode run through, then switching to live mode.

## Non-goals

- Per-request (metered) billing, prices stored in the API, refunds or proration logic: Stripe
  handles those.
- Billing for premium+.
