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

#[cfg(test)]
mod test {
    use super::solve;

    const EXAMPLE: &str = indoc::indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn test() {
        let (p1, p2) = solve(EXAMPLE);
        assert_eq!(p1, 186276);
        assert_eq!(p2, 193050);
    }
}
