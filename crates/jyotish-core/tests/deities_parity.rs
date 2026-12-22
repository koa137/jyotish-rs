//! Parity of the Rust presiding deities with the former TypeScript
//! (`desktop/src/lib/deities.ts`, removed after this passed; it and the
//! fixture script `desktop/scripts/deity-fixture.ts` are in commit 1883140).
//! Run with a fixture from that script:
//! `JYOTISH_DEITY_FIXTURE=<file> cargo test -p jyotish-core --test deities_parity -- --ignored`

use jyotish_core::deities::deity_for;
use serde_json::{json, Value};

#[test]
#[ignore]
fn deities_match_typescript() {
    let path = std::env::var("JYOTISH_DEITY_FIXTURE").expect("set JYOTISH_DEITY_FIXTURE");
    let rows: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut bad = Vec::new();
    for row in &rows {
        let code = row["code"].as_str().unwrap();
        let lon = row["lon"].as_f64().unwrap();
        let got = match deity_for(code, lon) {
            None => Value::Null,
            Some(d) => {
                let mut v = json!({ "name": d.name, "description": d.description });
                if let Some(n) = d.division {
                    v["division"] = json!(n);
                }
                if let Some(m) = d.meta {
                    v["meta"] = json!(m);
                }
                v
            }
        };
        if got != row["deity"] {
            bad.push(format!("{code} {lon}: rust {got} vs ts {}", row["deity"]));
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {} rows differ, e.g.:\n{}",
        bad.len(),
        rows.len(),
        bad[..bad.len().min(20)].join("\n")
    );
    println!("{} rows match", rows.len());
}
