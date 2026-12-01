use std::collections::{BTreeMap, HashMap};

pub fn solve(s: &str) -> (u64, u64) {
    let mut count: HashMap<_, usize> = HashMap::new();
    for line in s.lines() {
        let v: u32 = line.parse().unwrap();
        *count.entry(v).or_default() += 1;
    }
    let vs: BTreeMap<_, _> = count.iter().map(|(k, v)| (*v, *k)).collect();
    let p1 = vs.values().map(|v| u64::from(*v)).rev().take(3).product();
    let p2 = vs.values().map(|v| u64::from(*v)).take(3).product();

    (p1, p2)
}
