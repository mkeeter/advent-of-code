use std::collections::{BTreeSet, HashSet};

pub fn solve(s: &str) -> (usize, usize) {
    let mut map = BTreeSet::new();
    for (y, line) in s.lines().enumerate() {
        let y = i16::try_from(y).unwrap();
        for (x, c) in line.chars().enumerate() {
            let x = i16::try_from(x).unwrap();
            match c {
                '#' => {
                    map.insert((x, y));
                }
                '.' => (),
                _ => panic!("invalid character `{c}`"),
            }
        }
    }

    let mut part1 = 0usize;
    for p @ (x, y) in map.iter().cloned() {
        for ny in map
            .range(p..)
            .skip(1)
            .take_while(|(nx, _ny)| *nx == x)
            .map(|(_nx, ny)| *ny)
        {
            assert!(ny > y);
            let offset = ny - y;
            let nx = x + offset;
            if map.contains(&(nx, y)) && map.contains(&(nx, ny)) {
                part1 += 1;
            }
        }
    }

    let mut part2 = 0;
    let mut map = map.into_iter().collect::<HashSet<_>>();
    let trees = map.iter().cloned().collect::<Vec<_>>();
    for (i, (ax, ay)) in trees.iter().cloned().enumerate() {
        for (bx, by) in trees[i + 1..].iter().cloned() {
            let dx = ax - bx;
            let dy = ay - by;
            if map.contains(&(bx - dy, by + dx))
                && map.contains(&(ax - dy, ay + dx))
            {
                part2 += 1;
            }
        }
        map.remove(&(ax, ay));
    }
    (part1, part2)
}

#[cfg(test)]
mod test {
    use super::solve;
    use indoc::indoc;

    fn p1(s: &str) -> usize {
        solve(s).0
    }

    fn p2(s: &str) -> usize {
        solve(s).1
    }

    #[test]
    fn part1() {
        assert_eq!(
            p1(indoc! {"
                #...#
                .....
                .....
                .....
                #...#
            "}),
            1
        );
        assert_eq!(
            p1(indoc! {"
                .#..#
                .....
                .....
                .#..#
                .....
            "}),
            1
        );
        assert_eq!(
            p1(indoc! {"
                .....
                .....
                .##..
                .##..
                .....
            "}),
            1
        );
        assert_eq!(
            p1(indoc! {"
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "}),
            1
        );
        assert_eq!(
            p1(indoc! {"
                #..#
                .##.
                .##.
                #..#
            "}),
            2
        );
        assert_eq!(
            p1(indoc! {"
                #...#
                .....
                ..#.#
                .....
                #.#.#
            "}),
            2
        );
        assert_eq!(
            p1(indoc! {"
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#
            "}),
            2
        );
        assert_eq!(
            p1(indoc! {"
                .##..
                .##.#
                .....
                #.##.
                ..##.
            "}),
            2
        );
        assert_eq!(
            p1(indoc! {"
                #.#.#
                .....
                #.#.#
                .....
                #.#.#
            "}),
            5
        );
        assert_eq!(
            p1(indoc! {"
                #####
                #####
                #####
                #####
                #####
            "}),
            30
        );
    }

    #[test]
    fn part2() {
        assert_eq!(
            p2(indoc! {"
                #...#
                .....
                .....
                .....
                #...#
            "}),
            1
        );
        assert_eq!(
            p2(indoc! {"
                .#...
                ....#
                .....
                #....
                ...#.
            "}),
            1
        );
        assert_eq!(
            p2(indoc! {"
                ..#..
                .....
                #...#
                .....
                ..#..
            "}),
            1
        );
        assert_eq!(
            p2(indoc! {"
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....
            "}),
            1
        );
        assert_eq!(
            p2(indoc! {"
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#
            "}),
            6
        );
        assert_eq!(
            p2(indoc! {"
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..
            "}),
            6
        );
        assert_eq!(
            p2(indoc! {"
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "}),
            5
        );
        assert_eq!(
            p2(indoc! {"
                #######
                #######
                #######
                #######
                #######
                #######
                #######
            "}),
            196
        );
    }
}
