use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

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

fn resolve<'a>(target: &'a str, rules: &[Rule<'a>]) -> (i64, i64) {
    // Time for Gaussian elimination!
    let solved = rules
        .iter()
        .filter_map(|r| {
            if let Rule::Pos { n, .. } = r {
                Some(*n)
            } else {
                None
            }
        })
        .collect::<BTreeSet<_>>();
    let mut nodes = rules
        .iter()
        .flat_map(|r| match r {
            Rule::Pos { n, .. } => [Some(*n), None, None],
            Rule::Offset { from, to, .. } => [Some(*from), Some(*to), None],
            Rule::Between { a, n, b } => [Some(*a), Some(*n), Some(*b)],
        })
        .flatten()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    nodes.sort_by_key(|r| solved.contains(r));
    println!("PRESOLVED: {}", solved.len());

    #[derive(Copy, Clone, Debug, Hash, PartialEq, Eq, Ord, PartialOrd)]
    enum Key<'a> {
        X(&'a str),
        Y(&'a str),
        Output,
    }

    let mut eqns = rules
        .iter()
        .flat_map(|r| {
            let mut rx = BTreeMap::new();
            let mut ry = BTreeMap::new();
            match r {
                Rule::Pos { n, x, y } => {
                    rx.insert(Key::X(n), 1);
                    rx.insert(Key::Output, *x);

                    ry.insert(Key::Y(n), 1);
                    ry.insert(Key::Output, *y);
                }
                Rule::Offset { from, dx, dy, to } => {
                    rx.insert(Key::X(to), 1);
                    rx.insert(Key::X(from), -1);
                    rx.insert(Key::Output, *dx);

                    ry.insert(Key::Y(to), 1);
                    ry.insert(Key::Y(from), -1);
                    ry.insert(Key::Output, *dy);
                }
                Rule::Between { a, n, b } => {
                    rx.insert(Key::X(a), 1);
                    rx.insert(Key::X(b), 1);
                    rx.insert(Key::X(n), -2);

                    ry.insert(Key::Y(a), 1);
                    ry.insert(Key::Y(b), 1);
                    ry.insert(Key::Y(n), -2);
                }
            }
            [rx, ry]
        })
        .collect::<Vec<_>>();

    // This is the part that actually does Gaussian elimination
    for i in 0.. {
        for row in 0..eqns.len() {
            let k = if row % 2 == 0 {
                Key::X(nodes[row / 2])
            } else {
                Key::Y(nodes[row / 2])
            };
            // Find an equation with a non-zero value for this key and swap it into
            // this row.
            let Some((i, _e)) = eqns[row..]
                .iter()
                .enumerate()
                .filter(|(_i, e)| e.get(&k).is_some_and(|v| *v != 0))
                .max_by_key(|(_i, e)| e.len())
            else {
                continue;
            };
            eqns.swap(row, i + row);

            // Then reduce all subsequent rows
            let (e, rest) = eqns.split_at_mut(row + 1);
            let e = e.last().unwrap();
            let v = e[&k];
            for r in rest {
                if let Some(&u) = r.get(&k) {
                    for (k, w) in e {
                        let ent = r.entry(*k).or_default();
                        *ent *= v;
                        *ent -= w * u;
                    }
                    assert_eq!(r.get(&k).cloned(), Some(0));
                }
                r.retain(|_k, v| *v != 0);
            }
        }

        let solved = eqns
            .iter()
            .filter_map(|e| {
                if e.len() == 2
                    && let Some(o) = e.get(&Key::Output)
                    && let Some((k, v)) = e.iter().next()
                {
                    Some((*k, (*v, *o)))
                } else {
                    None
                }
            })
            .collect::<BTreeMap<_, _>>();
        if let Some(dx) = solved.get(&Key::X(target))
            && let Some(dy) = solved.get(&Key::Y(target))
        {
            println!("GOT IT");
        }
        println!("solved {} / {}", solved.len(), eqns.len());

        nodes.swap(0, i + 1);
    }

    panic!("ahhhH");
    (0, 0)
}

pub fn solve(s: &str) -> (String, String) {
    let rules = s.trim().lines().map(parse).collect::<Vec<_>>();

    let (p1x, p1y) = resolve("SHOVEL", &rules);
    let (p2x, p2y) = resolve("X", &rules);

    (format!("{p1x},{p1y}"), format!("{p2x},{p2y}"))
}

#[cfg(test)]
mod test {
    use super::{parse, resolve};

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
        let rules = EXAMPLE.trim().lines().map(parse).collect::<Vec<_>>();
        assert_eq!(resolve("SHOVEL", &rules), (10185, 13797));
    }
}
