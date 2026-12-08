fn get_password(seed: &str, start: usize, length: usize) -> String {
    let mut out = String::with_capacity(length);
    for i in 0..length {
        out.push(seed.as_bytes()[get_pos(seed.len(), start + i)] as char);
    }
    out
}

/// Returns a position in the range `0..seed_len`
fn get_pos(seed_len: usize, mut i: usize) -> usize {
    // Here's the idea:
    // We have a seed of some length.  Then, starting at offset 0, we have
    // chunk: 1  2  3  4  5  6  7  8 ... etc chunks
    // sum:   1  3  6 10 15 21 28 36
    // This is the harmonic series!  After term n, it has summed length
    //  (n + 1) / 2 * n
    //  => (n^2 + n) / 2
    //
    // Let's say we want to find n for some i such that S(n) = i
    //  n^2 + n = i*2
    //  (-1 ± sqrt(1 + 4 * i * 2)) / 2
    //
    // Then, sprinkle off-by-one fixes everywhere and season to taste.
    while i >= seed_len {
        // We'll work relative from the end of the seed here
        let i_ = i - seed_len;

        // Find which chunk we're in, i.e.
        // i_: 0 1 2 3 4 5 6 7 8 9
        // c:  1 2 2 3 3 3 4 4 4 4
        let p = (-1.0 + ((1 + 4 * i_ * 2) as f64).sqrt()) / 2.0;
        let c = p.floor() as usize + 1;
        let chunk_start = (c - 1) * c / 2;

        // Find our offset from the chunk start
        let offset = i_ - chunk_start;

        // That chunk contains characters at offsets s[c - 1..][..c] reversed
        let offset_rev = c - offset - 1;
        i = c + offset_rev - 1;
    }
    i
}

pub fn solve(s: &str) -> (String, String) {
    let mut iter = s.lines();
    let seed = iter.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start: usize = iter
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let length: usize = iter
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();
    let part1 = get_password(seed, start - 1, length);
    let part2 = get_password(seed, start - 1 + 100000000000000, length);
    (part1, part2)
}

#[cfg(test)]
mod test {
    use super::solve;

    const EXAMPLE: &str = indoc::indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
    "};

    #[test]
    fn part1() {
        assert_eq!(solve(EXAMPLE).0, "dceacbed");
    }

    #[test]
    fn part2() {
        assert_eq!(solve(EXAMPLE).1, "edebcaac");
    }
}
