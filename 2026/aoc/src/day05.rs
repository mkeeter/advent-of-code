use std::collections::HashSet;

#[derive(Copy, Clone, Debug)]
enum Button {
    Num(u64),
    Add(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Num(a) => write!(f, "[{a}]"),
            Button::Add(a) => write!(f, "[+{a}]"),
            Button::Mul(a) => write!(f, "[*{a}]"),
            Button::Div(a) => write!(f, "[/{a}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Oct => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

impl Button {
    fn apply(&self, mut prev: u64) -> u64 {
        match *self {
            Button::Num(v) => prev * 10 + v,
            Button::Add(v) => prev + v,
            Button::Mul(v) => prev * v,
            Button::Div(v) => prev / v,
            // Special-case for replacing a plain 0
            Button::Replace(0, b) if prev == 0 => b,
            Button::Replace(a, b) => {
                let mut out = prev;
                let mut digit = 1;
                while prev > 0 {
                    let rem = prev % 10;
                    if rem == a {
                        out -= rem * digit;
                        out += b * digit;
                    }
                    digit *= 10;
                    prev /= 10;
                }
                out
            }
            Button::Bksp => prev / 10,
            Button::Oct => {
                let mut out = 0;
                let mut digit = 1;
                while prev > 0 {
                    let rem = prev % 8;
                    out += rem * digit;
                    prev /= 8;
                    digit *= 10;
                }
                out
            }
        }
    }

    fn parse(s: &str) -> Button {
        let s = s.trim();
        let s = s.strip_prefix('[').unwrap();
        let s = s.strip_suffix(']').unwrap();
        match s {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ if let Ok(v) = s.parse::<u64>() => Button::Num(v),
            _ if let Some(s) = s.strip_prefix('*')
                && let Ok(v) = s.parse::<u64>() =>
            {
                Button::Mul(v)
            }
            _ if let Some(s) = s.strip_prefix('+')
                && let Ok(v) = s.parse::<u64>() =>
            {
                Button::Add(v)
            }
            _ if let Some(s) = s.strip_prefix('/')
                && let Ok(v) = s.parse::<u64>() =>
            {
                Button::Div(v)
            }
            _ if let Ok(vs) = s
                .split("->")
                .map(|s| s.parse::<u64>())
                .collect::<Result<Vec<u64>, _>>()
                && vs.len() == 2 =>
            {
                Button::Replace(vs[0], vs[1])
            }
            _ => panic!("could not parse '{s}'"),
        }
    }
}

pub fn solve(s: &str) -> (u64, u64) {
    let buttons = s.split(' ').map(Button::parse).collect::<Vec<_>>();

    // We'll reuse these allocations using std::mem::swap
    let mut values = vec![0u64];
    let mut next = vec![];

    let mut seen = HashSet::new();
    for _ in 0..3 {
        for &d in &values {
            for b in &buttons {
                let v = b.apply(d);
                if seen.insert(v) {
                    next.push(v);
                }
            }
        }
        std::mem::swap(&mut values, &mut next);
        next.clear();
    }
    let part1 = seen.iter().cloned().sum();

    // We'll start from our previous set of numbers, filtered to 4 digits
    values.retain(|v| *v <= 9999);
    seen.retain(|v| *v <= 9999);
    loop {
        let prev_count = seen.len();
        for &d in &values {
            for b in &buttons {
                let v = b.apply(d);
                if v <= 9999 && seen.insert(v) {
                    next.push(v);
                }
            }
        }
        if seen.len() == prev_count {
            break;
        }
        std::mem::swap(&mut values, &mut next);
        next.clear();
    }
    let part2 = seen.iter().cloned().sum();

    (part1, part2)
}

#[cfg(test)]
mod test {
    use super::{Button, solve};

    #[test]
    fn button() {
        assert_eq!(Button::Num(1).apply(0), 1);
        assert_eq!(Button::Num(5).apply(1), 15);
        assert_eq!(Button::Oct.apply(123), 173);
        assert_eq!(Button::Oct.apply(173), 255);
        assert_eq!(Button::Bksp.apply(26), 2);
        assert_eq!(Button::Replace(1, 8).apply(101), 808);
    }

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1() {
        assert_eq!(solve(EXAMPLE).0, 4268);
    }

    #[test]
    fn part2() {
        assert_eq!(solve(EXAMPLE).1, 35332647);
    }
}
