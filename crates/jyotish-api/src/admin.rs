//! `jyotish-api admin …`: manage keys in the key database.

use crate::db::{Db, Tier};
use crate::quota::day_of;

/// The admin commands, for errors and `--help`.
pub const USAGE: &str = "Usage: jyotish-api admin <command>
  issue --email <address> [--tier free|premium]   create an active key and print it
  revoke <prefix>                                  revoke a key
  set-tier <prefix> <free|premium>                 change a key's tier
  list                                             every key (prefix, address, tier, dates, status)
  usage [--days N]                                 requests per day (default 30 days)
  forget <address>                                 delete an address's keys and usage
The database is JYOTISH_DB (default jyotish-api.db).";

fn usage<T>() -> Result<T, String> {
    Err(USAGE.to_string())
}

fn date(t: i64) -> String {
    day_of(t)
}

fn tier(s: &str) -> Result<Tier, String> {
    Tier::parse(s).ok_or_else(|| format!("Tier must be free or premium, not {s}.\n\n{USAGE}"))
}

/// The value after `--name`, if present.
fn flag<'a>(args: &'a [String], name: &str) -> Result<Option<&'a str>, String> {
    match args.iter().position(|a| a == name) {
        None => Ok(None),
        Some(i) => args.get(i + 1).map(|v| Some(v.as_str())).ok_or_else(|| USAGE.to_string()),
    }
}

/// Run an admin command (`args` after `admin`); the text to print.
pub fn run(db: &Db, args: &[String], now: i64) -> Result<String, String> {
    let Some(cmd) = args.first() else { return usage() };
    let rest = &args[1..];
    match cmd.as_str() {
        "issue" => {
            // Only `--email <address>` and `--tier <tier>`, each once, with a value.
            let mut i = 0;
            while i < rest.len() {
                let ok = matches!(rest[i].as_str(), "--email" | "--tier")
                    && rest.get(i + 1).is_some_and(|v| !v.starts_with("--"))
                    && rest.iter().filter(|a| *a == &rest[i]).count() == 1;
                if !ok {
                    return usage();
                }
                i += 2;
            }
            let Some(email) = flag(rest, "--email")? else { return usage() };
            let t = match flag(rest, "--tier")? {
                Some(t) => tier(t)?,
                None => Tier::Free,
            };
            let email = email.trim().to_lowercase();
            if !crate::signup::looks_like_email(&email) {
                return Err(format!("{email} doesn't look like an email address.\n\n{USAGE}"));
            }
            let key = db.create_key(&email, t, true, now)?;
            Ok(format!(
                "Issued a {} key for {email} (any previous key for this address is revoked):\n\n    {key}\n\n\
                 It is shown only now; give it to its owner.",
                t.as_str()
            ))
        }
        "revoke" => {
            let [prefix] = rest else { return usage() };
            let row = db.revoke(prefix, now)?;
            Ok(format!("Revoked {} ({}).", row.prefix, row.email))
        }
        "set-tier" => {
            let [prefix, t] = rest else { return usage() };
            let row = db.set_tier(prefix, tier(t)?)?;
            Ok(format!("{} ({}) is now {}.", row.prefix, row.email, row.tier.as_str()))
        }
        "list" => {
            if !rest.is_empty() {
                return usage();
            }
            let rows = db.list()?;
            let mut out = format!(
                "{:<12}  {:<32}  {:<7}  {:<10}  {:<10}  {}\n",
                "prefix", "address", "tier", "created", "last used", "status"
            );
            for (k, last) in rows {
                let status = if k.revoked_at.is_some() {
                    "revoked"
                } else if k.activated_at.is_some() {
                    "active"
                } else {
                    "pending"
                };
                out += &format!(
                    "{:<12}  {:<32}  {:<7}  {:<10}  {:<10}  {status}\n",
                    k.prefix,
                    k.email,
                    k.tier.as_str(),
                    date(k.created_at),
                    last.unwrap_or_else(|| "-".into())
                );
            }
            Ok(out)
        }
        "usage" => {
            let days = match flag(rest, "--days")? {
                Some(d) => d.parse::<u32>().map_err(|_| USAGE.to_string())?,
                None => 30,
            };
            if rest.len() != if flag(rest, "--days")?.is_some() { 2 } else { 0 } {
                return usage();
            }
            let mut out =
                format!("{:<10}  {:>9}  {:>9}  {:>9}  busiest keys\n", "day", "no key", "free", "premium");
            for d in db.usage(days, &day_of(now))? {
                let top = d.top.iter().map(|(p, n)| format!("{p} {n}")).collect::<Vec<_>>().join(", ");
                out += &format!("{:<10}  {:>9}  {:>9}  {:>9}  {top}\n", d.day, d.anonymous, d.free, d.premium);
            }
            Ok(out)
        }
        "forget" => {
            let [email] = rest else { return usage() };
            let n = db.forget(&email.trim().to_lowercase())?;
            Ok(format!("Deleted {n} key(s) and the usage of {email}."))
        }
        _ => usage(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Db, Tier};

    const NOW: i64 = 1_797_940_800; // 2026-12-22 12:00 UTC

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn issue_prints_a_usable_key() {
        let db = Db::open_in_memory().unwrap();
        let out = run(&db, &args("issue --email p@example.com --tier premium"), NOW).unwrap();
        let key = out.split_whitespace().find(|w| crate::keys::looks_like_key(w)).expect("a key");
        let row = db.find(key).unwrap().unwrap();
        assert_eq!(row.tier, Tier::Premium);
        assert!(row.activated_at.is_some());
        assert!(run(&db, &args("issue --email x@example.com --tier gold"), NOW).is_err());
    }

    #[test]
    fn issue_refuses_malformed_arguments() {
        let db = Db::open_in_memory().unwrap();
        for bad in [
            "issue --email --tier premium",
            "issue --email not-an-address",
            "issue --email a@example.com --teir premium",
            "issue --email a@example.com extra",
        ] {
            assert!(run(&db, &args(bad), NOW).is_err(), "{bad}");
        }
        assert!(db.list().unwrap().is_empty());
    }

    #[test]
    fn revoke_and_set_tier_by_prefix() {
        let db = Db::open_in_memory().unwrap();
        let key = db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        let p = crate::keys::prefix(&key);
        run(&db, &args(&format!("set-tier {p} premium")), NOW).unwrap();
        assert_eq!(db.find(&key).unwrap().unwrap().tier, Tier::Premium);
        run(&db, &args(&format!("revoke {p}")), NOW).unwrap();
        assert!(db.find(&key).unwrap().unwrap().revoked_at.is_some());
    }

    #[test]
    fn list_shows_status_without_raw_keys() {
        let db = Db::open_in_memory().unwrap();
        let a = db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        db.create_key("a@example.com", Tier::Free, false, NOW + 1).unwrap();
        db.take("a@example.com", "2026-12-22", 10).unwrap();
        let out = run(&db, &args("list"), NOW).unwrap();
        assert!(out.contains("a@example.com") && out.contains("active") && out.contains("pending"), "{out}");
        assert!(out.contains("2026-12-22"));
        assert!(!out.contains(&a));
        assert!(out.split_whitespace().filter(|w| w.starts_with("jrs_")).all(|w| w.len() <= 12), "{out}");
    }

    #[test]
    fn usage_totals_by_tier() {
        let db = Db::open_in_memory().unwrap();
        db.create_key("f@example.com", Tier::Free, true, NOW).unwrap();
        for _ in 0..3 {
            db.take("f@example.com", "2026-12-22", 100).unwrap();
        }
        db.take(crate::db::ANONYMOUS, "2026-12-22", u32::MAX).unwrap();
        let out = run(&db, &args("usage --days 2"), NOW).unwrap();
        let today = out.lines().find(|l| l.starts_with("2026-12-22")).expect("today's row");
        let cols: Vec<&str> = today.split_whitespace().collect();
        assert_eq!(&cols[1..4], &["1", "3", "0"], "{out}");
        assert!(out.lines().any(|l| l.starts_with("2026-12-21")));
    }

    #[test]
    fn forget_removes_the_address() {
        let db = Db::open_in_memory().unwrap();
        let key = db.create_key("a@example.com", Tier::Free, true, NOW).unwrap();
        let out = run(&db, &args("forget a@example.com"), NOW).unwrap();
        assert!(out.contains('1'));
        assert!(db.find(&key).unwrap().is_none());
    }

    #[test]
    fn unknown_command_prints_usage() {
        let db = Db::open_in_memory().unwrap();
        for bad in ["", "frobnicate", "revoke", "set-tier jrs_x", "usage --days x"] {
            let err = run(&db, &args(bad), NOW).unwrap_err();
            assert!(err.contains("Usage"), "{bad}: {err}");
        }
    }
}
