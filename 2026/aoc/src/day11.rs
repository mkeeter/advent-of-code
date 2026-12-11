use std::collections::BTreeSet;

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

pub fn solve(s: &str) -> (i64, i64) {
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

    /*
    let mut accs = BTreeSet::new();
    accs.insert(2026i64);
    for o in ops.iter().rev() {
        let mut next = BTreeSet::new();
        if let Some(c) = o.cond {
            panic!("can't handle conditions yet");
        }
    }
    */

    (acc, 0)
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
