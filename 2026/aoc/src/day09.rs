use std::collections::{BTreeMap, BTreeSet};

fn get_constrained(
    map: &BTreeMap<(i64, i64), char>,
    x: i64,
    y: i64,
) -> Option<char> {
    let n = map.get(&(x, y - 1)).cloned().unwrap_or('#');
    let s = map.get(&(x, y + 1)).cloned().unwrap_or('#');
    let e = map.get(&(x + 1, y)).cloned().unwrap_or('#');
    let w = map.get(&(x - 1, y)).cloned().unwrap_or('#');
    #[rustfmt::skip]
    let c = match (n, s, e, w) {
        // Any pattern with two blocked sides is solved
        ('#'|'J'|'L'|'-','#'|'7'|'F'|'-', _,              _             )=> '-',
        ('#'|'J'|'L'|'-', _,             '#'|'L'|'F'|'|', _             )=> '7',
        ('#'|'J'|'L'|'-', _,              _,             '#'|'J'|'7'|'|')=> 'F',
        ( _,             '#'|'7'|'F'|'-','#'|'L'|'F'|'|', _             )=> 'J',
        ( _,             '#'|'7'|'F'|'-', _,             '#'|'J'|'7'|'|')=> 'L',
        ( _,              _,             '#'|'L'|'F'|'|','#'|'J'|'7'|'|')=> '|',

        // Any pattern with two connected sides is also solved
        ( _,          _,         '7'|'J'|'-','F'|'L'|'-')=> '-',
        ( _,         '|'|'L'|'J', _,         'F'|'L'|'-')=> '7',
        ( _,         '|'|'L'|'J','7'|'J'|'-', _         )=> 'F',
        ('|'|'7'|'F', _,          _,         'F'|'L'|'-')=> 'J',
        ('|'|'7'|'F', _,         '7'|'J'|'-', _         )=> 'L',
        ('|'|'7'|'F','|'|'J'|'L', _,          _         )=> '|',

        _ => return None,
    };
    Some(c)
}

pub fn solve(s: &str) -> (usize, usize) {
    let mut map = BTreeMap::new();
    let mut todo = BTreeSet::new();
    for (y, line) in s.lines().enumerate() {
        let y = i64::try_from(y).unwrap();
        for (x, c) in line.chars().enumerate() {
            let x = i64::try_from(x).unwrap();
            map.insert((x, y), c);
            if c == '.' {
                todo.insert((x, y));
            }
        }
    }

    let mut next = BTreeSet::new();
    while !todo.is_empty() {
        next.clear();
        for &(x, y) in &todo {
            if map.get(&(x, y)).is_none_or(|c| *c != '.') {
                continue;
            }
            let n = map.get(&(x, y - 1)).cloned().unwrap_or('#');
            let s = map.get(&(x, y + 1)).cloned().unwrap_or('#');
            let e = map.get(&(x + 1, y)).cloned().unwrap_or('#');
            let w = map.get(&(x - 1, y)).cloned().unwrap_or('#');
            #[rustfmt::skip]
            let c = match (n, s, e, w) {
                // Any pattern with two blocked sides is solved
                ('#'|'J'|'L'|'-', '#'|'7'|'F'|'-', _, _) => '-',
                ('#'|'J'|'L'|'-', _,               '#'|'L'|'F'|'|', _) => '7',
                ('#'|'J'|'L'|'-', _, _, '#'|'J'|'7'|'|') => 'F',
                (_, '#'|'7'|'F'|'-', '#'|'L'|'F'|'|', _) => 'J',
                (_, '#'|'7'|'F'|'-', _, '#'|'J'|'7'|'|') => 'L',
                (_, _, '#'|'L'|'F'|'|', '#'|'J'|'7'|'|') => '|',

                // Any pattern with two connected sides is also solved
                (_, _, '7'|'J'|'-', 'F'|'L'|'-') => '-',
                (_, '|'|'L'|'J', _, 'F'|'L'|'-') => '7',
                (_, '|'|'L'|'J', '7'|'J'|'-', _) => 'F',
                ('|'|'7'|'F', _, _, 'F'|'L'|'-') => 'J',
                ('|'|'7'|'F', _, '7'|'J'|'-', _) => 'L',
                ('|'|'7'|'F', '|'|'J'|'L', _, _) => '|',

                _ => continue,
            };
            // New places to check are adjacent to modified tiles
            map.insert((x, y), c);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                next.insert((x + dx, y + dy));
            }
        }
        std::mem::swap(&mut todo, &mut next);
    }

    let part1 = map
        .iter()
        .map(|((x, y), c)| {
            let s = match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            usize::try_from(s * (1 + y + x * 1000)).unwrap()
        })
        .sum();

    (part1, 0)
}

#[cfg(test)]
mod test {
    use super::solve;
    use indoc::indoc;

    #[test]
    fn part1() {
        assert_eq!(
            solve(indoc::indoc! {"
                F-7
                |#|
                L-J
            "})
            .0,
            50104
        );
        assert_eq!(
            solve(indoc! {"
                ...#..
                ......
                F...F.
                L..7..
                ......
                ...#..
            "})
            .0,
            290521
        );
        assert_eq!(
            solve(indoc! {"
                ..........
                .|.F..|...
                ..|....-..
                ...L.F-..J
                L...#...-.
                .....-...|
                ..7#L..|..
                |.........
                ..||..-.-.
                ..........
            "})
            .0,
            1853455
        );
    }

    #[test]
    fn part2() {
        assert_eq!(
            solve(indoc! {"
                F-7#F7
                L.....
                F..JF.
                L..7..
                F.....
                L-J#LJ
            "})
            .1,
            662985
        );
        assert_eq!(
            solve(indoc! {"
                F7F-.....7
                |||F..|L..
                ..||FJL-..
                ...LJF-..J
                L..7#L..-7
                F..JF-.F7|
                |F7#L..|||
                |||F...JLJ
                ||||..---7
                LJLJL----J
            "})
            .0,
            2663193
        );
    }
}
