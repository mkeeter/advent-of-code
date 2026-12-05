use std::collections::BTreeSet;

pub fn solve(s: &str) -> (usize, usize) {
    let mut map = BTreeSet::new();
    let width = s.lines().next().unwrap().len();
    let height = s.lines().count();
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

    // Bit-packed occupancy map
    struct Map {
        data: Vec<u64>,
        width: usize,
    }
    impl Map {
        fn contains(&self, pos: &(i16, i16)) -> bool {
            let Ok(x) = usize::try_from(pos.0) else {
                return false;
            };
            let Ok(y) = usize::try_from(pos.1) else {
                return false;
            };
            let i = x + y * self.width;
            let Some(d) = self.data.get(i / 64) else {
                return false;
            };
            d & (1 << (i % 64)) != 0
        }
        fn index(&self, pos: &(i16, i16)) -> usize {
            let x = usize::try_from(pos.0).unwrap();
            let y = usize::try_from(pos.1).unwrap();
            x + y * self.width
        }
        fn remove(&mut self, pos: &(i16, i16)) {
            let i = self.index(pos);
            self.data[i / 64] &= !(1 << (i % 64))
        }
        fn insert(&mut self, pos: &(i16, i16)) {
            let i = self.index(pos);
            self.data[i / 64] |= 1 << (i % 64)
        }
    }
    let trees = map.iter().cloned().collect::<Vec<_>>();
    let mut map = Map {
        data: vec![0; (width * height).div_ceil(64)],
        width,
    };
    for t in &trees {
        map.insert(t);
    }
    let mut part2 = 0;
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
