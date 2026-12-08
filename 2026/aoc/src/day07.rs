use std::collections::BTreeMap;

#[derive(Copy, Clone, Debug)]
enum Rule<'a> {
    /// `n` is at `x,y`
    Pos { n: &'a str, x: i64, y: i64 },
    /// The `to` location is at `from + dx,dy`
    Offset {
        from: &'a str,
        dx: i64,
        dy: i64,
        to: &'a str,
    },
    /// The location is at `(a + b) / 2`
    Between { a: &'a str, n: &'a str, b: &'a str },
}

impl<'a> std::fmt::Display for Rule<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Rule::Pos { n, x, y } => write!(f, "{n} is at {x},{y}"),
            Rule::Offset { dx, dy, from, to } => write!(
                f,
                "{to} is {}{},{}{} from {from}",
                if *dx >= 0 { '+' } else { '-' },
                dx.abs(),
                if *dy >= 0 { '+' } else { '-' },
                dy.abs(),
            ),
            Rule::Between { a, n, b } => {
                write!(f, "{n} is between {a} and {b}")
            }
        }
    }
}

fn parse_num(s: &str) -> i64 {
    if let Some(s) = s.strip_prefix('+') {
        s.parse().unwrap()
    } else if let Some(s) = s.strip_prefix('-') {
        let v: i64 = s.parse().unwrap();
        -v
    } else {
        panic!("can't parse '{s}' as ±integer");
    }
}

fn parse(s: &str) -> Rule<'_> {
    let mut iter = s.split(' ');
    let name = iter.next().expect("could not get name");
    assert_eq!(iter.next().unwrap(), "is");
    let t = iter.next().unwrap();
    match t {
        "at" => {
            let mut num = iter.next().unwrap().split(',');
            let x = num.next().unwrap().parse().unwrap();
            let y = num.next().unwrap().parse().unwrap();
            Rule::Pos { x, y, n: name }
        }
        "between" => {
            let a = iter.next().unwrap();
            assert_eq!(iter.next().unwrap(), "and");
            let b = iter.next().unwrap();
            Rule::Between { a, n: name, b }
        }
        _ => {
            let mut num = t.split(',');
            let dx = parse_num(num.next().unwrap());
            let dy = parse_num(num.next().unwrap());
            assert_eq!(iter.next().unwrap(), "from");
            let from = iter.next().unwrap();
            Rule::Offset {
                dx,
                dy,
                from,
                to: name,
            }
        }
    }
}

fn parse_rules(s: &str) -> Vec<Rule<'_>> {
    s.trim().lines().map(parse).collect()
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Ord, PartialOrd)]
enum Key<'a> {
    Var(&'a str),
    Pos(&'a str),
    Const,
}

/// Solve a system of equations with Gaussian elimination
fn solve_ge<'a, const N: usize>(
    targets: [&'a str; N],
    mut eqns: Vec<BTreeMap<Key<'a>, i64>>,
) -> [i64; N] {
    // Add a dummy equation.  We expect the Pos(target) to be eliminated,
    // leaving the Var and a Const with the true value
    for t in targets {
        eqns.push([(Key::Pos(t), -1), (Key::Var(t), 1)].into_iter().collect());
    }

    // This is the part that actually does Gaussian elimination
    for row in 0..eqns.len() {
        let (&k, _) = eqns[row].iter().next().unwrap();

        // Then reduce all subsequent rows
        let (e, rest) = eqns.split_at_mut(row + 1);
        let e = e.last().unwrap();
        let v = e[&k];
        for r in rest {
            if let Some(&u) = r.get(&k) {
                for value in r.values_mut() {
                    *value *= v;
                }
                for (k, w) in e {
                    let ent = r.entry(*k).or_default();
                    *ent -= w * u;
                }
                assert_eq!(r.get(&k).cloned(), Some(0));
                r.retain(|_k, v| *v != 0);
                // Poor man's GCD to avoid overflows
                for p in [2, 3, 5, 7] {
                    while r.values().all(|v| v % p == 0) {
                        r.values_mut().for_each(|v| *v /= p)
                    }
                }
            }
        }
    }

    let mut out = [0i64; N];
    for (o, t) in out.iter_mut().zip(targets).rev() {
        let out = eqns.pop().unwrap();
        // This happens to work without back-substitution, lucky us!
        assert_eq!(out.len(), 2);
        *o = out[&Key::Const] / out[&Key::Var(t)];
    }
    out
}

fn resolve<'a, const N: usize>(
    targets: [&'a str; N],
    rules: &[Rule<'a>],
) -> [(i64, i64); N] {
    // We'll build separate systems of equations for X and Y, since they are
    // totally independent (and we might as well minimize matrix size)
    let mut eqns_x = vec![];
    let mut eqns_y = vec![];
    for r in rules {
        let mut rx = BTreeMap::new();
        let mut ry = BTreeMap::new();
        match r {
            Rule::Pos { n, x, y } => {
                rx.insert(Key::Pos(n), 1);
                rx.insert(Key::Const, *x);

                ry.insert(Key::Pos(n), 1);
                ry.insert(Key::Const, *y);
            }
            Rule::Offset { from, dx, dy, to } => {
                rx.insert(Key::Pos(to), 1);
                rx.insert(Key::Pos(from), -1);
                rx.insert(Key::Const, *dx);

                ry.insert(Key::Pos(to), 1);
                ry.insert(Key::Pos(from), -1);
                ry.insert(Key::Const, *dy);
            }
            Rule::Between { a, n, b } => {
                rx.insert(Key::Pos(a), 1);
                rx.insert(Key::Pos(b), 1);
                rx.insert(Key::Pos(n), -2);

                ry.insert(Key::Pos(a), 1);
                ry.insert(Key::Pos(b), 1);
                ry.insert(Key::Pos(n), -2);
            }
        }
        eqns_x.push(rx);
        eqns_y.push(ry);
    }

    let x = solve_ge(targets, eqns_x);
    let y = solve_ge(targets, eqns_y);
    let mut out = [(0i64, 0i64); N];
    for (i, o) in out.iter_mut().enumerate() {
        *o = (x[i], y[i]);
    }
    out
}

pub fn solve(s: &str) -> (String, String) {
    let rules = parse_rules(s);

    let [p1, p2] = resolve(["SHOVEL", "X"], &rules);

    (format!("{},{}", p1.0, p1.1), format!("{},{}", p2.0, p2.1))
}

#[cfg(test)]
mod test {
    use super::{parse_rules, resolve};

    const EXAMPLE: &str = indoc::indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};
    #[test]
    fn part1() {
        let rules = parse_rules(EXAMPLE);
        assert_eq!(resolve(["SHOVEL"], &rules)[0], (10185, 13797));
    }
}
