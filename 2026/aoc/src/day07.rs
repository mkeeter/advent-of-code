use std::collections::{HashMap, hash_map::Entry};

#[derive(Debug)]
enum Rule<'a> {
    Pos {
        x: i64,
        y: i64,
    },
    /// The location is at `from + dx,dy`
    Offset {
        dx: i64,
        dy: i64,
        from: &'a str,
    },
    /// The location is at `(a + b) / 2`
    Between {
        a: &'a str,
        b: &'a str,
    },
    /// The location is at `b + (b - a)`
    Beyond {
        a: &'a str,
        b: &'a str,
    },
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

fn parse(s: &str) -> (&str, Rule<'_>) {
    let mut iter = s.split(' ');
    let name = iter.next().expect("could not get name");
    assert_eq!(iter.next().unwrap(), "is");
    let t = iter.next().unwrap();
    let p = match t {
        "at" => {
            let mut num = iter.next().unwrap().split(',');
            let x = num.next().unwrap().parse().unwrap();
            let y = num.next().unwrap().parse().unwrap();
            Rule::Pos { x, y }
        }
        "between" => {
            let a = iter.next().unwrap();
            assert_eq!(iter.next().unwrap(), "and");
            let b = iter.next().unwrap();
            Rule::Between { a, b }
        }
        _ => {
            let mut num = t.split(',');
            let dx = parse_num(num.next().unwrap());
            let dy = parse_num(num.next().unwrap());
            assert_eq!(iter.next().unwrap(), "from");
            let from = iter.next().unwrap();
            Rule::Offset { dx, dy, from }
        }
    };
    (name, p)
}

fn resolve<'a>(
    target: &'a str,
    map: &mut HashMap<&'a str, Rule<'a>>,
) -> (i64, i64) {
    println!("resolving {target} with {:?}", map[target]);
    let p = match map[target] {
        Rule::Pos { x, y } => (x, y),
        Rule::Offset { dx, dy, from } => {
            let (x, y) = resolve(from, map);
            (x + dx, y + dy)
        }
        Rule::Between { a, b } => {
            let (ax, ay) = resolve(a, map);
            let (bx, by) = resolve(b, map);
            ((ax + bx) / 2, (ay + by) / 2)
        }
        Rule::Beyond { a, b } => {
            let (ax, ay) = resolve(a, map);
            let (bx, by) = resolve(b, map);
            (bx + (bx - ax), by + (by - ay))
        }
    };
    map.insert(target, Rule::Pos { x: p.0, y: p.1 });
    p
}

pub fn solve(s: &str) -> (String, String) {
    let mut map: HashMap<_, _> = s.trim().lines().map(parse).collect();
    let (p1x, p1y) = resolve("SHOVEL", &mut map);

    // We'll add additional constraints to the map to improve its solvability
    let extras = map
        .iter()
        .flat_map(|(name, pos)| match pos {
            Rule::Offset { dx, dy, from } => vec![(
                *from,
                Rule::Offset {
                    dx: -dx,
                    dy: -dy,
                    from: name,
                },
            )],
            Rule::Between { a, b } => vec![
                (*b, Rule::Beyond { a, b: name }),
                (*a, Rule::Beyond { a: b, b: name }),
            ],
            _ => vec![],
        })
        .collect::<Vec<_>>();
    for (k, v) in extras {
        match map.entry(k) {
            Entry::Vacant(e) => {
                e.insert(v);
            }
            Entry::Occupied(mut e) => match e.get() {
                Rule::Pos { .. } | Rule::Offset { .. } => (),
                Rule::Between { .. } | Rule::Beyond { .. } => {
                    e.insert(v);
                }
            },
        }
    }
    println!();
    let (p2x, p2y) = resolve("X", &mut map);

    (format!("{p1x},{p1y}"), format!("{p2x},{p2y}"))
}

#[cfg(test)]
mod test {
    use super::solve;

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
        assert_eq!(solve(EXAMPLE).0, "10185,13797");
    }
}
