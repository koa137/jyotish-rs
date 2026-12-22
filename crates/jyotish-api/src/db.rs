//! The key store: keys, per-address daily usage and (hashed) sign-up records,
//! in SQLite.

use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};

use crate::keys;

/// The `usage` row for requests made without a key.
pub const ANONYMOUS: &str = "anonymous";

/// A key's tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Free,
    Premium,
    /// Premium with limits negotiated per customer, stored on the key.
    PremiumPlus,
}

impl Tier {
    pub fn as_str(self) -> &'static str {
        match self {
            Tier::Free => "free",
            Tier::Premium => "premium",
            Tier::PremiumPlus => "premium+",
        }
    }
    pub fn parse(s: &str) -> Option<Tier> {
        match s {
            "free" => Some(Tier::Free),
            "premium" => Some(Tier::Premium),
            "premium+" => Some(Tier::PremiumPlus),
            _ => None,
        }
    }
}

/// A stored key (never the key itself).
#[derive(Clone, Debug)]
pub struct KeyRow {
    pub id: i64,
    pub prefix: String,
    pub email: String,
    pub tier: Tier,
    pub created_at: i64,
    pub activated_at: Option<i64>,
    pub revoked_at: Option<i64>,
    /// A premium+ key's own (per day, per minute) limits.
    pub limits: Option<(u32, u32)>,
}

/// One day's requests: anonymous, by tier, and the busiest addresses (shown
/// by their key's prefix).
#[derive(Clone, Debug)]
pub struct UsageDay {
    pub day: String,
    pub anonymous: u64,
    pub free: u64,
    pub premium: u64,
    pub premium_plus: u64,
    pub top: Vec<(String, u64)>,
}

/// The key store.
pub struct Db {
    pub(crate) conn: Mutex<Connection>,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS keys (
    id INTEGER PRIMARY KEY,
    hash TEXT NOT NULL UNIQUE,
    prefix TEXT NOT NULL,
    email TEXT NOT NULL,
    tier TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    activated_at INTEGER,
    revoked_at INTEGER
);
CREATE INDEX IF NOT EXISTS keys_email ON keys (email);
CREATE INDEX IF NOT EXISTS keys_prefix ON keys (prefix);
CREATE TABLE IF NOT EXISTS usage (
    who TEXT NOT NULL,
    day TEXT NOT NULL,
    count INTEGER NOT NULL,
    PRIMARY KEY (who, day)
);
CREATE TABLE IF NOT EXISTS signups (
    ip_hash TEXT NOT NULL,
    email_hash TEXT NOT NULL,
    at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS signups_at ON signups (at);
CREATE TABLE IF NOT EXISTS subscriptions (
    subscription_id TEXT PRIMARY KEY,
    customer_id TEXT NOT NULL,
    email TEXT NOT NULL,
    status TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS subscriptions_email ON subscriptions (email);
CREATE TABLE IF NOT EXISTS stripe_events (
    event_id TEXT PRIMARY KEY,
    received_at INTEGER NOT NULL
);
";

fn e(err: rusqlite::Error) -> String {
    format!("database error: {err}")
}

fn row_to_key(r: &rusqlite::Row) -> rusqlite::Result<KeyRow> {
    let tier: String = r.get("tier")?;
    Ok(KeyRow {
        id: r.get("id")?,
        prefix: r.get("prefix")?,
        email: r.get("email")?,
        tier: Tier::parse(&tier).unwrap_or(Tier::Free),
        created_at: r.get("created_at")?,
        activated_at: r.get("activated_at")?,
        revoked_at: r.get("revoked_at")?,
        limits: match (r.get::<_, Option<i64>>("per_day")?, r.get::<_, Option<i64>>("per_min")?) {
            (Some(d), Some(m)) => Some((d as u32, m as u32)),
            _ => None,
        },
    })
}

const KEY_COLS: &str = "id, prefix, email, tier, created_at, activated_at, revoked_at, per_day, per_min";

impl Db {
    /// Open (or create) the database at `path`, in WAL mode.
    pub fn open(path: &str) -> Result<Db, String> {
        let conn = Connection::open(path).map_err(e)?;
        conn.pragma_update(None, "journal_mode", "WAL").map_err(e)?;
        // Safe with WAL; a power cut can lose at most the last few counts.
        conn.pragma_update(None, "synchronous", "NORMAL").map_err(e)?;
        conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(e)?;
        Self::init(conn)
    }

    /// A throwaway in-memory database, for tests.
    pub fn open_in_memory() -> Result<Db, String> {
        Self::init(Connection::open_in_memory().map_err(e)?)
    }

    fn init(conn: Connection) -> Result<Db, String> {
        conn.execute_batch(SCHEMA).map_err(e)?;
        // Added with premium+: per-key limits (a database from before gains them).
        let cols: Vec<String> = conn
            .prepare("SELECT name FROM pragma_table_info('keys')")
            .map_err(e)?
            .query_map([], |r| r.get(0))
            .map_err(e)?
            .collect::<Result<_, _>>()
            .map_err(e)?;
        for col in ["per_day", "per_min"] {
            if !cols.iter().any(|c| c == col) {
                conn.execute(&format!("ALTER TABLE keys ADD COLUMN {col} INTEGER"), []).map_err(e)?;
            }
        }
        Ok(Db { conn: Mutex::new(conn) })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Create a key for `email` and return it (the only time it exists in
    /// the clear). An active key revokes the address's other keys; a pending
    /// one waits for [`Db::activate`].
    pub fn create_key(&self, email: &str, tier: Tier, active: bool, now: i64) -> Result<String, String> {
        let key = keys::generate();
        let mut conn = self.lock();
        let tx = conn.transaction().map_err(e)?;
        if active {
            tx.execute(
                "UPDATE keys SET revoked_at = ?2 WHERE email = ?1 AND revoked_at IS NULL",
                params![email, now],
            )
            .map_err(e)?;
        }
        tx.execute(
            "INSERT INTO keys (hash, prefix, email, tier, created_at, activated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![keys::hash(&key), keys::prefix(&key), email, tier.as_str(), now, active.then_some(now)],
        )
        .map_err(e)?;
        tx.commit().map_err(e)?;
        Ok(key)
    }

    /// The stored key matching `key`, if any.
    pub fn find(&self, key: &str) -> Result<Option<KeyRow>, String> {
        self.lock()
            .query_row(&format!("SELECT {KEY_COLS} FROM keys WHERE hash = ?1"), [keys::hash(key)], row_to_key)
            .optional()
            .map_err(e)
    }

    /// Activate a pending key: it takes the tier of the address's most
    /// recently active key, which (with any other key) is revoked.
    pub fn activate(&self, id: i64, now: i64) -> Result<(), String> {
        let mut conn = self.lock();
        let tx = conn.transaction().map_err(e)?;
        let email: String = tx.query_row("SELECT email FROM keys WHERE id = ?1", [id], |r| r.get(0)).map_err(e)?;
        let previous: Option<(String, Option<i64>, Option<i64>)> = tx
            .query_row(
                "SELECT tier, per_day, per_min FROM keys WHERE email = ?1 AND id != ?2 AND activated_at IS NOT NULL
                 ORDER BY activated_at DESC, id DESC LIMIT 1",
                params![email, id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(e)?;
        if let Some((tier, per_day, per_min)) = previous {
            tx.execute(
                "UPDATE keys SET tier = ?2, per_day = ?3, per_min = ?4 WHERE id = ?1",
                params![id, tier, per_day, per_min],
            )
            .map_err(e)?;
        }
        tx.execute(
            "UPDATE keys SET revoked_at = ?3 WHERE email = ?1 AND id != ?2 AND revoked_at IS NULL",
            params![email, id, now],
        )
        .map_err(e)?;
        tx.execute("UPDATE keys SET activated_at = ?2 WHERE id = ?1", params![id, now]).map_err(e)?;
        tx.commit().map_err(e)
    }

    /// The address's active (activated, unrevoked) key.
    pub fn active_key_for(&self, email: &str) -> Result<Option<KeyRow>, String> {
        self.lock()
            .query_row(
                &format!(
                    "SELECT {KEY_COLS} FROM keys WHERE email = ?1 AND activated_at IS NOT NULL
                     AND revoked_at IS NULL ORDER BY activated_at DESC LIMIT 1"
                ),
                [email],
                row_to_key,
            )
            .optional()
            .map_err(e)
    }

    /// The one key whose prefix starts with `prefix` (at least 8 characters,
    /// case-sensitive), or an error naming the matches.
    fn by_prefix(conn: &Connection, prefix: &str) -> Result<KeyRow, String> {
        if prefix.chars().count() < 8 {
            return Err(format!(
                "Give at least 8 characters of the key's prefix (as `admin list` shows), not {prefix:?}."
            ));
        }
        let mut stmt = conn
            .prepare(&format!("SELECT {KEY_COLS} FROM keys WHERE substr(prefix, 1, length(?1)) = ?1"))
            .map_err(e)?;
        let rows: Vec<KeyRow> =
            stmt.query_map([prefix], row_to_key).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        match rows.len() {
            0 => Err(format!("No key starts with {prefix}.")),
            1 => Ok(rows.into_iter().next().unwrap()),
            _ => Err(format!(
                "{prefix} matches {} keys; give more of it:\n{}",
                rows.len(),
                rows.iter().map(|r| format!("  {} {}", r.prefix, r.email)).collect::<Vec<_>>().join("\n")
            )),
        }
    }

    /// Revoke the key with this prefix.
    pub fn revoke(&self, prefix: &str, now: i64) -> Result<KeyRow, String> {
        let conn = self.lock();
        let mut row = Self::by_prefix(&conn, prefix)?;
        conn.execute("UPDATE keys SET revoked_at = ?2 WHERE id = ?1 AND revoked_at IS NULL", params![row.id, now])
            .map_err(e)?;
        row.revoked_at = row.revoked_at.or(Some(now));
        Ok(row)
    }

    /// Change the tier of the key with this prefix. Premium+ needs its
    /// (per day, per minute) limits; any other tier clears them.
    pub fn set_tier(&self, prefix: &str, tier: Tier, limits: Option<(u32, u32)>) -> Result<KeyRow, String> {
        let limits = match (tier, limits) {
            (Tier::PremiumPlus, Some(l)) => Some(l),
            (Tier::PremiumPlus, None) => return Err("premium+ needs --per-day and --per-min limits.".into()),
            (_, Some(_)) => return Err("Only premium+ keys have their own limits.".into()),
            (_, None) => None,
        };
        let conn = self.lock();
        let mut row = Self::by_prefix(&conn, prefix)?;
        conn.execute(
            "UPDATE keys SET tier = ?2, per_day = ?3, per_min = ?4 WHERE id = ?1",
            params![row.id, tier.as_str(), limits.map(|l| l.0), limits.map(|l| l.1)],
        )
        .map_err(e)?;
        row.tier = tier;
        row.limits = limits;
        Ok(row)
    }

    /// Set a premium+ key's (per day, per minute) limits.
    pub fn set_limits(&self, prefix: &str, per_day: u32, per_min: u32) -> Result<KeyRow, String> {
        let conn = self.lock();
        let mut row = Self::by_prefix(&conn, prefix)?;
        if row.tier != Tier::PremiumPlus {
            return Err(format!(
                "{} is {}, not premium+; only premium+ keys have their own limits.",
                row.prefix,
                row.tier.as_str()
            ));
        }
        conn.execute(
            "UPDATE keys SET per_day = ?2, per_min = ?3 WHERE id = ?1",
            params![row.id, per_day, per_min],
        )
        .map_err(e)?;
        row.limits = Some((per_day, per_min));
        Ok(row)
    }

    /// Every key, with the last day its address made a request.
    pub fn list(&self) -> Result<Vec<(KeyRow, Option<String>)>, String> {
        let conn = self.lock();
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {KEY_COLS}, (SELECT MAX(day) FROM usage WHERE usage.who = keys.email) AS last_day
                 FROM keys ORDER BY created_at, id"
            ))
            .map_err(e)?;
        let rows = stmt
            .query_map([], |r| Ok((row_to_key(r)?, r.get::<_, Option<String>>("last_day")?)))
            .map_err(e)?
            .collect::<Result<_, _>>()
            .map_err(e)?;
        Ok(rows)
    }

    /// Count one request for `who` on `day` if it has had fewer than `limit`;
    /// the new count, or `None` when the day's limit is reached. Atomic.
    pub fn take(&self, who: &str, day: &str, limit: u32) -> Result<Option<u32>, String> {
        if limit == 0 {
            return Ok(None);
        }
        self.lock()
            .query_row(
                "INSERT INTO usage (who, day, count) VALUES (?1, ?2, 1)
                 ON CONFLICT (who, day) DO UPDATE SET count = count + 1 WHERE count < ?3
                 RETURNING count",
                params![who, day, limit as i64],
                |r| r.get::<_, i64>(0),
            )
            .optional()
            .map(|c| c.map(|c| c as u32))
            .map_err(e)
    }

    /// Requests per day for the `days` days ending `today` (newest first).
    pub fn usage(&self, days: u32, today: &str) -> Result<Vec<UsageDay>, String> {
        let today = chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d").map_err(|err| err.to_string())?;
        let conn = self.lock();
        let tier_of = "(SELECT tier FROM keys k WHERE k.email = u.who ORDER BY (k.revoked_at IS NULL) DESC, k.id DESC LIMIT 1)";
        let mut out = Vec::new();
        for back in 0..days.max(1) {
            let day = (today - chrono::Duration::days(back as i64)).format("%Y-%m-%d").to_string();
            let sum = |cond: &str| -> Result<u64, String> {
                conn.query_row(
                    &format!("SELECT COALESCE(SUM(count), 0) FROM usage u WHERE u.day = ?1 AND {cond}"),
                    [&day],
                    |r| r.get::<_, i64>(0),
                )
                .map(|n| n as u64)
                .map_err(e)
            };
            let anonymous = sum(&format!("u.who = '{ANONYMOUS}'"))?;
            let free = sum(&format!("{tier_of} = 'free'"))?;
            let premium = sum(&format!("{tier_of} = 'premium'"))?;
            let premium_plus = sum(&format!("{tier_of} = 'premium+'"))?;
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT (SELECT prefix FROM keys k WHERE k.email = u.who ORDER BY (k.revoked_at IS NULL) DESC, k.id DESC LIMIT 1),
                            u.count FROM usage u WHERE u.day = ?1 AND u.who != '{ANONYMOUS}' AND {tier_of} IS NOT NULL
                     ORDER BY u.count DESC LIMIT 5"
                ))
                .map_err(e)?;
            let top = stmt
                .query_map([&day], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64)))
                .map_err(e)?
                .collect::<Result<_, _>>()
                .map_err(e)?;
            out.push(UsageDay { day, anonymous, free, premium, premium_plus, top });
        }
        Ok(out)
    }

    /// Note a sign-up by its hashed IP and address.
    pub fn record_signup(&self, ip_hash: &str, email_hash: &str, now: i64) -> Result<(), String> {
        self.lock()
            .execute(
                "INSERT INTO signups (ip_hash, email_hash, at) VALUES (?1, ?2, ?3)",
                params![ip_hash, email_hash, now],
            )
            .map(|_| ())
            .map_err(e)
    }

    /// Sign-ups since `since` from this hashed IP or for this hashed address.
    pub fn signups_since(
        &self,
        ip_hash: Option<&str>,
        email_hash: Option<&str>,
        since: i64,
    ) -> Result<u32, String> {
        let (col, val) = match (ip_hash, email_hash) {
            (Some(ip), _) => ("ip_hash", ip),
            (None, Some(em)) => ("email_hash", em),
            (None, None) => return Ok(0),
        };
        self.lock()
            .query_row(
                &format!("SELECT COUNT(*) FROM signups WHERE {col} = ?1 AND at >= ?2"),
                params![val, since],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n as u32)
            .map_err(e)
    }

    /// Note a Stripe event id; false if it was already seen (Stripe can
    /// deliver an event more than once).
    pub fn record_event(&self, id: &str, now: i64) -> Result<bool, String> {
        self.lock()
            .execute(
                "INSERT OR IGNORE INTO stripe_events (event_id, received_at) VALUES (?1, ?2)",
                params![id, now],
            )
            .map(|n| n == 1)
            .map_err(e)
    }

    /// Store a subscription's state as of `at` (the event's creation time).
    /// False, and nothing written, if what's stored is newer: events can
    /// arrive out of order.
    pub fn upsert_subscription(
        &self,
        sub_id: &str,
        customer_id: &str,
        email: &str,
        status: &str,
        at: i64,
    ) -> Result<bool, String> {
        self.lock()
            .execute(
                "INSERT INTO subscriptions (subscription_id, customer_id, email, status, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (subscription_id) DO UPDATE SET status = ?4, updated_at = ?5
                 WHERE updated_at <= ?5 AND status NOT IN ('canceled', 'incomplete_expired')",
                params![sub_id, customer_id, email, status, at],
            )
            .map(|n| n == 1)
            .map_err(e)
    }

    /// Forget a Stripe event, so a retried delivery is applied again (after
    /// applying it failed).
    pub fn forget_event(&self, id: &str) -> Result<(), String> {
        self.lock().execute("DELETE FROM stripe_events WHERE event_id = ?1", [id]).map(|_| ()).map_err(e)
    }

    /// Whether the address has a subscription other than `except` that's
    /// still paying or being retried.
    pub fn has_live_subscription(&self, email: &str, except: &str) -> Result<bool, String> {
        self.lock()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM subscriptions WHERE email = ?1 AND subscription_id != ?2
                 AND status IN ('active', 'trialing', 'past_due'))",
                params![email, except],
                |r| r.get(0),
            )
            .map_err(e)
    }

    /// A subscription's (email, status, updated_at).
    pub fn subscription(&self, sub_id: &str) -> Result<Option<(String, String, i64)>, String> {
        self.lock()
            .query_row(
                "SELECT email, status, updated_at FROM subscriptions WHERE subscription_id = ?1",
                [sub_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(e)
    }

    /// Delete an address's keys, usage and subscription records (a deletion
    /// request). Returns the number of keys deleted.
    pub fn forget(&self, email: &str) -> Result<usize, String> {
        let conn = self.lock();
        conn.execute("DELETE FROM usage WHERE who = ?1", [email]).map_err(e)?;
        conn.execute("DELETE FROM subscriptions WHERE email = ?1", [email]).map_err(e)?;
        conn.execute("DELETE FROM keys WHERE email = ?1", [email]).map_err(e)
    }

    /// Drop usage older than 400 days and sign-up records older than 2 days.
    pub fn prune(&self, now: i64) -> Result<(), String> {
        let cutoff = chrono::DateTime::from_timestamp(now - 400 * 86400, 0)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        let conn = self.lock();
        conn.execute("DELETE FROM usage WHERE day < ?1", [cutoff]).map_err(e)?;
        conn.execute("DELETE FROM signups WHERE at < ?1", [now - 2 * 86400]).map_err(e)?;
        conn.execute("DELETE FROM stripe_events WHERE received_at < ?1", [now - 30 * 86400]).map_err(e)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys;

    const NOW: i64 = 1_797_811_200; // 2026-12-21 00:00 UTC

    #[test]
    fn writes_are_synced_normally_in_wal_mode() {
        let dir = std::env::temp_dir().join(format!("jyotish-db-sync-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = Db::open(dir.join("k.db").to_str().unwrap()).unwrap();
        let sync: i64 = db.conn.lock().unwrap().query_row("PRAGMA synchronous", [], |r| r.get(0)).unwrap();
        assert_eq!(sync, 1, "NORMAL");
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prefixes_must_be_long_enough_and_match_case() {
        let db = Db::open_in_memory().unwrap();
        let key = db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        for short in ["", "jrs_", "jrs_ab"] {
            assert!(db.revoke(short, NOW).is_err(), "{short:?}");
        }
        let p = keys::prefix(&key);
        let flipped: String = p
            .chars()
            .map(|c| if c.is_ascii_uppercase() { c.to_ascii_lowercase() } else { c.to_ascii_uppercase() })
            .collect();
        if flipped[4..] != p[4..] {
            assert!(db.revoke(&flipped, NOW).is_err(), "a different-case prefix must not match");
        }
        assert!(db.find(&key).unwrap().unwrap().revoked_at.is_none());
        assert!(db.revoke(&p, NOW).is_ok());
    }

    #[test]
    fn premium_plus_keeps_its_own_limits() {
        let db = Db::open_in_memory().unwrap();
        let key = db.create_key("c@example.com", Tier::PremiumPlus, true, NOW).unwrap();
        let p = keys::prefix(&key);
        db.set_limits(&p, 250_000, 2_000).unwrap();
        let row = db.find(&key).unwrap().unwrap();
        assert_eq!((row.tier, row.limits), (Tier::PremiumPlus, Some((250_000, 2_000))));
        assert_eq!(Tier::parse("premium+"), Some(Tier::PremiumPlus));
        // A replacement key inherits tier and limits.
        let new = db.create_key("c@example.com", Tier::Free, false, NOW + 1).unwrap();
        db.activate(db.find(&new).unwrap().unwrap().id, NOW + 2).unwrap();
        let row = db.find(&new).unwrap().unwrap();
        assert_eq!((row.tier, row.limits), (Tier::PremiumPlus, Some((250_000, 2_000))));
        // Leaving premium+ clears them; set_limits only applies to premium+.
        let np = keys::prefix(&new);
        db.set_tier(&np, Tier::Premium, None).unwrap();
        assert_eq!(db.find(&new).unwrap().unwrap().limits, None);
        assert!(db.set_limits(&np, 10, 1).is_err());
        assert!(db.set_tier(&np, Tier::PremiumPlus, None).is_err());
        db.set_tier(&np, Tier::PremiumPlus, Some((9, 3))).unwrap();
        assert_eq!(db.find(&new).unwrap().unwrap().limits, Some((9, 3)));
    }

    #[test]
    fn an_older_database_gains_the_limit_columns() {
        let dir = std::env::temp_dir().join(format!("jyotish-db-migrate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("old.db");
        let _ = std::fs::remove_file(&path);
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch(
                "CREATE TABLE keys (id INTEGER PRIMARY KEY, hash TEXT NOT NULL UNIQUE, prefix TEXT NOT NULL,
                 email TEXT NOT NULL, tier TEXT NOT NULL, created_at INTEGER NOT NULL, activated_at INTEGER,
                 revoked_at INTEGER);
                 INSERT INTO keys (hash, prefix, email, tier, created_at, activated_at)
                 VALUES ('h', 'jrs_OLDKEY00', 'old@example.com', 'premium', 1, 1);",
            )
            .unwrap();
        }
        let db = Db::open(path.to_str().unwrap()).unwrap();
        let rows = db.list().unwrap();
        assert_eq!((rows[0].0.tier, rows[0].0.limits), (Tier::Premium, None));
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn events_are_recorded_once() {
        let db = Db::open_in_memory().unwrap();
        assert!(db.record_event("evt_1", NOW).unwrap());
        assert!(!db.record_event("evt_1", NOW + 5).unwrap());
        assert!(db.record_event("evt_2", NOW).unwrap());
    }

    #[test]
    fn older_subscription_updates_are_ignored() {
        let db = Db::open_in_memory().unwrap();
        assert!(db.upsert_subscription("sub_1", "cus_1", "a@example.com", "active", NOW).unwrap());
        assert!(db.upsert_subscription("sub_1", "cus_1", "a@example.com", "canceled", NOW + 10).unwrap());
        assert!(!db.upsert_subscription("sub_1", "cus_1", "a@example.com", "active", NOW + 5).unwrap());
        assert_eq!(db.subscription("sub_1").unwrap(), Some(("a@example.com".into(), "canceled".into(), NOW + 10)));
        assert_eq!(db.subscription("sub_x").unwrap(), None);
    }

    #[test]
    fn forget_also_drops_subscriptions() {
        let db = Db::open_in_memory().unwrap();
        db.upsert_subscription("sub_1", "cus_1", "a@example.com", "active", NOW).unwrap();
        db.forget("a@example.com").unwrap();
        assert_eq!(db.subscription("sub_1").unwrap(), None);
    }

    #[test]
    fn generated_keys_are_unique_and_well_formed() {
        let ks: std::collections::HashSet<String> = (0..1000).map(|_| keys::generate()).collect();
        assert_eq!(ks.len(), 1000);
        for k in &ks {
            assert!(k.starts_with("jrs_") && k.len() == 36, "{k}");
            assert!(k[4..].chars().all(|c| c.is_ascii_alphanumeric()));
            assert!(keys::looks_like_key(k));
            assert_eq!(keys::prefix(k).len(), 12);
        }
        assert!(!keys::looks_like_key("jrs_short"));
    }

    #[test]
    fn only_the_hash_is_stored() {
        let db = Db::open_in_memory().unwrap();
        let key = db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        let conn = db.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT * FROM keys").unwrap();
        let n = stmt.column_count();
        let mut rows = stmt.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for i in 0..n {
                let v: rusqlite::types::Value = row.get(i).unwrap();
                if let rusqlite::types::Value::Text(s) = v {
                    assert_ne!(s, key);
                }
            }
        }
    }

    #[test]
    fn a_new_active_key_revokes_the_previous_one() {
        let db = Db::open_in_memory().unwrap();
        let old = db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        let new = db.create_key("a@example.com", Tier::Free, true, NOW + 1).unwrap();
        assert!(db.find(&old).unwrap().unwrap().revoked_at.is_some());
        assert!(db.find(&new).unwrap().unwrap().revoked_at.is_none());
        assert_eq!(db.active_key_for("a@example.com").unwrap().unwrap().prefix, keys::prefix(&new));
    }

    #[test]
    fn activation_inherits_tier() {
        let db = Db::open_in_memory().unwrap();
        let old = db.create_key("a@example.com", Tier::Premium, true, NOW).unwrap();
        let new = db.create_key("a@example.com", Tier::Free, false, NOW + 1).unwrap();
        let pending = db.find(&new).unwrap().unwrap();
        assert!(pending.activated_at.is_none());
        // Pending: the old key still works.
        assert!(db.find(&old).unwrap().unwrap().revoked_at.is_none());
        db.activate(pending.id, NOW + 2).unwrap();
        let now_active = db.find(&new).unwrap().unwrap();
        assert_eq!(now_active.tier, Tier::Premium);
        assert_eq!(now_active.activated_at, Some(NOW + 2));
        assert!(db.find(&old).unwrap().unwrap().revoked_at.is_some());
    }

    #[test]
    fn take_stops_at_the_limit() {
        let db = Db::open_in_memory().unwrap();
        let got: Vec<_> = (0..4).map(|_| db.take("a@example.com", "2026-12-22", 3).unwrap()).collect();
        assert_eq!(got, vec![Some(1), Some(2), Some(3), None]);
        assert_eq!(db.take("a@example.com", "2026-12-23", 3).unwrap(), Some(1));
    }

    #[test]
    fn ambiguous_prefixes_are_refused() {
        let db = Db::open_in_memory().unwrap();
        {
            let conn = db.conn.lock().unwrap();
            for (h, e) in [("h1", "a@example.com"), ("h2", "b@example.com")] {
                conn.execute(
                    "INSERT INTO keys (hash, prefix, email, tier, created_at, activated_at) VALUES (?1, 'jrs_AAAAAAAA', ?2, 'free', 0, 0)",
                    rusqlite::params![h, e],
                )
                .unwrap();
            }
        }
        let err = db.revoke("jrs_AAAA", NOW).unwrap_err();
        assert!(err.contains("a@example.com") && err.contains("b@example.com"), "{err}");
        assert!(db.revoke("jrs_ZZZZ", NOW).is_err());
    }

    #[test]
    fn set_tier_and_revoke_by_prefix() {
        let db = Db::open_in_memory().unwrap();
        let key = db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        let row = db.set_tier(&keys::prefix(&key), Tier::Premium, None).unwrap();
        assert_eq!(row.tier, Tier::Premium);
        db.revoke(&keys::prefix(&key), NOW).unwrap();
        assert!(db.find(&key).unwrap().unwrap().revoked_at.is_some());
    }

    #[test]
    fn forget_deletes_keys_and_usage() {
        let db = Db::open_in_memory().unwrap();
        let key = db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        db.take("a@example.com", "2026-12-22", 10).unwrap();
        db.take("b@example.com", "2026-12-22", 10).unwrap();
        assert_eq!(db.forget("a@example.com").unwrap(), 1);
        assert!(db.find(&key).unwrap().is_none());
        let usage = db.usage(1, "2026-12-22").unwrap();
        assert_eq!(usage[0].free, 0); // b has no key, a is gone
    }

    #[test]
    fn usage_totals_by_tier() {
        let db = Db::open_in_memory().unwrap();
        db.create_key("f@example.com", Tier::Free, true, NOW).unwrap();
        db.create_key("p@example.com", Tier::Premium, true, NOW).unwrap();
        for _ in 0..3 {
            db.take("f@example.com", "2026-12-22", 100).unwrap();
        }
        db.take("p@example.com", "2026-12-22", 100).unwrap();
        db.take(ANONYMOUS, "2026-12-22", u32::MAX).unwrap();
        let u = db.usage(2, "2026-12-22").unwrap();
        let today = u.iter().find(|d| d.day == "2026-12-22").unwrap();
        assert_eq!((today.anonymous, today.free, today.premium), (1, 3, 1));
        assert_eq!(today.top[0].1, 3);
        assert!(today.top[0].0.starts_with("jrs_"));
    }

    #[test]
    fn signups_are_counted_by_hash() {
        let db = Db::open_in_memory().unwrap();
        db.record_signup("iphash", "emailhash", NOW).unwrap();
        db.record_signup("iphash", "other", NOW).unwrap();
        assert_eq!(db.signups_since(Some("iphash"), None, NOW - 10).unwrap(), 2);
        assert_eq!(db.signups_since(None, Some("emailhash"), NOW - 10).unwrap(), 1);
        assert_eq!(db.signups_since(Some("iphash"), None, NOW + 10).unwrap(), 0);
    }

    #[test]
    fn prune_drops_old_rows() {
        let db = Db::open_in_memory().unwrap();
        db.take("a@example.com", "2025-01-01", 10).unwrap();
        db.take("a@example.com", "2026-12-22", 10).unwrap();
        db.record_signup("ip", "e", NOW - 3 * 86400).unwrap();
        db.prune(NOW).unwrap();
        let conn = db.conn.lock().unwrap();
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM usage", [], |r| r.get(0)).unwrap();
        let s: i64 = conn.query_row("SELECT COUNT(*) FROM signups", [], |r| r.get(0)).unwrap();
        assert_eq!((n, s), (1, 0));
    }
}
