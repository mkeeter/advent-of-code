#[derive(Copy, Clone, Debug)]
enum Value {
    Acc,
    Const(i64),
}

#[derive(Copy, Clone, Debug)]
enum Cond {
    GreaterThan(i64),
    LessThan(i64),
}

#[derive(Copy, Clone, Debug)]
struct Instruction {
    op: Op,
    value: i64,
    cond: Option<Cond>,
}

#[derive(Copy, Clone, Debug)]
enum Op {
    // acc + value
    Add,
    // value - acc
    Sub,
}

fn parse_value(s: &str) -> Value {
    if s == "acc" {
        Value::Acc
    } else {
        Value::Const(s.parse().unwrap())
    }
}

fn parse(s: &str) -> Instruction {
    let mut iter = s.split(' ');
    assert_eq!(iter.next(), Some("acc"));
    assert_eq!(iter.next(), Some("="));
    let lhs = parse_value(iter.next().unwrap());
    let op = match iter.next() {
        Some("+") => Op::Add,
        Some("-") => Op::Sub,
        c => panic!("invalid op {c:?}"),
    };
    let rhs = parse_value(iter.next().unwrap());
    let cond = match iter.next() {
        Some("if") => {
            assert_eq!(iter.next(), Some("acc"));
            let cond = match iter.next() {
                Some("<") => Cond::LessThan,
                Some(">") => Cond::GreaterThan,
                c => panic!("invalid condition {c:?}"),
            };
            let v = iter.next().unwrap().parse().unwrap();
            Some(cond(v))
        }
        None => None,
        c => panic!("invalid conditional {c:?}"),
    };
    let (op, value) = match (op, lhs, rhs) {
        (Op::Add, Value::Acc, Value::Const(c)) => (Op::Add, c),
        (Op::Add, Value::Const(c), Value::Acc) => (Op::Add, c),
        (Op::Sub, Value::Acc, Value::Const(c)) => (Op::Add, -c),
        (Op::Sub, Value::Const(c), Value::Acc) => (Op::Sub, c),
        (_, Value::Const(..), Value::Const(..)) => {
            panic!("can't have two const values in line '{s}'")
        }
        (_, Value::Acc, Value::Acc) => {
            panic!("can't have two acc values in line '{s}'")
        }
    };

    Instruction { op, value, cond }
}

pub fn solve(s: &str) -> (i64, usize) {
    let ops = s.lines().map(parse).collect::<Vec<Instruction>>();
    let mut acc = 2026;
    for o in &ops {
        if let Some(c) = o.cond {
            match c {
                Cond::GreaterThan(i) => {
                    if acc <= i {
                        continue;
                    }
                }
                Cond::LessThan(i) => {
                    if acc >= i {
                        continue;
                    }
                }
            }
        }
        acc = match o.op {
            Op::Add => acc + o.value,
            Op::Sub => o.value - acc,
        }
    }
    let part1 = acc;

    let mut accs = vec![Range {
        start: 2026,
        end: 2026,
    }];
    for o in ops.iter().rev() {
        let mut next = vec![];
        // Any value which violated the condition can be passed straight through
        for &r in &accs {
            match o.cond {
                Some(Cond::GreaterThan(i)) => {
                    if r.end <= i {
                        next.push(r);
                    } else if r.start <= i {
                        next.push(Range {
                            start: r.start,
                            end: i,
                        });
                    }
                }
                Some(Cond::LessThan(i)) => {
                    if r.start >= i {
                        next.push(r);
                    } else if r.end >= i {
                        next.push(Range {
                            start: i,
                            end: r.end,
                        })
                    }
                }
                None => (),
            }
        }
        // Do the math operation backwards, then filter by condition
        for &r in &accs {
            let r = match o.op {
                Op::Add => Range {
                    start: r.start - o.value,
                    end: r.end - o.value,
                },
                Op::Sub => Range {
                    start: o.value - r.end,
                    end: o.value - r.start,
                },
            };
            match o.cond {
                Some(Cond::GreaterThan(i)) => {
                    if r.start > i {
                        next.push(r);
                    } else if r.end > i {
                        next.push(Range {
                            start: i + 1,
                            end: r.end,
                        });
                    }
                }
                Some(Cond::LessThan(i)) => {
                    if r.end < i {
                        next.push(r);
                    } else if r.start < i {
                        next.push(Range {
                            start: r.start,
                            end: i - 1,
                        })
                    }
                }
                None => next.push(r),
            }
        }
        // Now for the fun part: merging adjacent ranges!
        next.sort();
        accs.clear();
        for n in next {
            if let Some(last) = accs.last_mut()
                && last.end + 1 == n.start
            {
                last.end = n.end;
            } else {
                accs.push(n);
            }
        }
    }
    let part2 = accs
        .iter()
        .map(|r| usize::try_from(r.end - r.start + 1).unwrap())
        .sum();

    (part1, part2)
}

/// Inclusive range
#[derive(Copy, Clone, PartialEq, Eq, Ord, PartialOrd)]
struct Range {
    start: i64,
    end: i64,
}

impl std::fmt::Debug for Range {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..={}", self.start, self.end)
    }
}

#[cfg(test)]
mod test {
    use super::solve;
    const EXAMPLE: &str = indoc::indoc! {"
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    "};

    #[test]
    fn part1() {
        assert_eq!(solve(EXAMPLE).0, 3545);
    }

    #[test]
    fn part2() {
        assert_eq!(solve(EXAMPLE).1, 40);
    }
}
