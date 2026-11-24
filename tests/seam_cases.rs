//! Checks the case data in `docs/spec/cases/` against its spec. The slice that builds a case runs it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use toml::{Table, Value};

fn read(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn data(stem: &str) -> Table {
    let path = format!("docs/spec/cases/{stem}.toml");
    read(&path)
        .parse()
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn named<'d>(data: &[&'d Table], kind: &str) -> BTreeMap<&'d str, &'d Value> {
    let of_kind = data.iter().filter_map(|d| d.get(kind)?.as_table());
    of_kind.flatten().map(|(n, v)| (n.as_str(), v)).collect()
}

fn list<'d>(value: &'d Value, key: &str) -> &'d [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn name<'d>(value: &'d Value, key: &str) -> Option<&'d str> {
    value.get(key).and_then(Value::as_str)
}

fn names<'d>(value: &'d Value, key: &str) -> impl Iterator<Item = &'d str> {
    list(value, key).iter().filter_map(Value::as_str)
}

/// Each word with three digits, a percent, or the length of an address or a txid, outside a link
/// target and an ADR's number.
fn figures(text: &str) -> BTreeSet<&str> {
    let outside_links = text.split("](").enumerate().map(|(i, part)| {
        let after_target = || part.split_once(')').map_or("", |(_, rest)| rest);
        if i == 0 { part } else { after_target() }
    });
    outside_links
        .flat_map(|part| part.split(|c: char| c.is_whitespace() || "`()[];".contains(c)))
        .map(|word| word.trim_matches([',', '.', ':', '"', '*', '?']))
        .filter(|word| {
            let digits = word.chars().filter(char::is_ascii_digit).count();
            !word.starts_with("ADR-")
                && (digits >= 3 || digits > 0 && word.ends_with('%') || word.len() >= 40)
        })
        .collect()
}

#[test]
fn lot_spec_states_no_worked_figure() {
    assert_eq!(figures(&read("docs/spec/lot.md")), BTreeSet::new());
}

#[test]
fn lot_blocks_match_the_seam_headings() {
    let (spec, lot) = (read("docs/spec/lot.md"), data("lot"));
    let seams = spec.split_once("\n## Seams\n").map_or("", |(_, s)| s);
    let mut headings: Vec<_> = seams
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .collect();
    let blocks = lot["block"].as_array().into_iter().flatten();
    let mut in_data: Vec<_> = blocks.filter_map(|b| name(b, "heading")).collect();
    headings.sort_unstable();
    in_data.sort_unstable();
    assert_eq!(in_data, headings);
}

#[test]
fn every_act_and_given_resolves_and_is_used() {
    let (worked, lot) = (data("worked-lot"), data("lot"));
    let of = |kind| named(&[&worked, &lot], kind);
    let (roots, acts, givens) = (of("root"), of("act"), of("given"));
    let (mut used_acts, mut used_givens) = (BTreeSet::new(), BTreeSet::new());
    let blocks = lot["block"].as_array().into_iter().flatten();
    for case in blocks.flat_map(|b| list(b, "case")) {
        used_acts.extend(name(case, "refuse").or_else(|| name(case, "leave")));
        let given = name(case, "reach").or_else(|| name(case, "given"));
        let mut at = given.unwrap_or_else(|| panic!("{case:?} names no given"));
        while !roots.contains_key(at) {
            let given = givens
                .get(at)
                .unwrap_or_else(|| panic!("`{at}` is not a given"));
            used_givens.insert(at);
            used_acts.extend(names(given, "acts"));
            at = name(given, "from").unwrap_or_else(|| panic!("`{at}` has no `from`"));
        }
    }
    for act in acts.values() {
        let one = ["sale", "payout", "act", "on"]
            .into_iter()
            .filter_map(|key| name(act, key));
        for other in one
            .chain(names(act, "sales"))
            .chain(names(act, "allocations"))
        {
            assert!(acts.contains_key(other), "`{other}` is not an act");
        }
    }
    assert_eq!(used_acts, acts.keys().copied().collect());
    assert_eq!(used_givens, givens.keys().copied().collect());
}
