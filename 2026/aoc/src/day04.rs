/// Checks whether a program of length `len` can reproduce the barcode `s`
fn check(s: &str, len: usize) -> bool {
    assert!(len > 0);
    let b = s.as_bytes();
    for mut i in 0..len {
        let mut prev = b'?';
        while i < b.len() {
            if b[i] != b'?' {
                if prev == b'?' {
                    prev = b[i];
                } else if prev != b[i] {
                    return false;
                }
            }
            i += len;
        }
    }
    true
}

/// Finds the minimum-length program to produce the barcode `s`
fn score(s: &str) -> usize {
    (1..).find(|i| check(s, *i)).unwrap()
}

pub fn solve(s: &str) -> (usize, usize) {
    let part1 = s.lines().map(score).sum();

    let b = s
        .lines()
        .fold(String::with_capacity(s.len()), |mut s, line| {
            s += line;
            s
        });
    let part2 = score(&b);

    (part1, part2)
}

#[cfg(test)]
mod test {
    use super::score;

    #[test]
    fn part1() {
        assert_eq!(score("rgbrgbrgbr"), 3);
        assert_eq!(score("?rv"), 2);
        assert_eq!(score("o??v???y"), 5);
        assert_eq!(score("??bg?v??"), 4);
        assert_eq!(score("??b?????"), 1);
    }

    #[test]
    fn part2() {
        assert_eq!(
            score(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}
