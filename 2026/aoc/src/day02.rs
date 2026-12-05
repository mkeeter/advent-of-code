use std::collections::HashMap;

fn roygvb() -> impl Iterator<Item = (usize, u8)> + Clone {
    std::iter::repeat(b"roygbv")
        .flatten()
        .cloned()
        .skip(1) // skip initial position
        .enumerate()
}
pub fn solve(s: &str) -> (usize, usize) {
    let mut iter = roygvb();

    for c in s.trim().bytes() {
        while iter.next().unwrap().1 != c {
            // keep going
        }
    }
    let part1 = iter.next().unwrap().0;

    let mut chars: HashMap<u8, usize> = HashMap::new();
    for c in s.trim().bytes() {
        *chars.entry(c).or_default() += 1;
    }

    let mut iter = roygvb();
    while !chars.is_empty() {
        // Check every available character to see which one goes farthest
        let (&best, n) = chars
            .iter_mut()
            .max_by_key(|(c, _)| {
                iter.clone().take_while(|v| v.1 != **c).count()
            })
            .unwrap();
        *n -= 1;
        if *n == 0 {
            chars.remove(&best);
        }
        while iter.next().unwrap().1 != best {
            // keep going
        }
    }
    let part2 = iter.next().unwrap().0;

    (part1, part2)
}

#[cfg(test)]
mod test {
    use super::solve;

    #[test]
    fn part1() {
        assert_eq!(solve("obbvb").0, 16);
        assert_eq!(solve("roygbv").0, 11);
        assert_eq!(solve("vbgyor").0, 30);
        assert_eq!(solve("vvvvvv").0, 35);
    }

    #[test]
    fn part2() {
        assert_eq!(solve("rybryb").1, 32);
        assert_eq!(solve("vrvbvg").1, 33);
        assert_eq!(solve("groovyyoyo").1, 55);
        assert_eq!(solve("roygbvroygbvroygbv").1, 103);
    }
}
