use std::collections::{BTreeMap, BTreeSet};

struct Map {
    width: usize,
    data: Vec<u8>,
}

impl From<BTreeMap<(i64, i64), char>> for Map {
    fn from(value: BTreeMap<(i64, i64), char>) -> Self {
        let (w, h) =
            value.last_key_value().map(|((x, y), _)| (*x, *y)).unwrap();
        let width = usize::try_from(w + 1).unwrap();
        let height = usize::try_from(h + 1).unwrap();
        let mut data = vec![0u8; width * height];
        for ((x, y), c) in value {
            let x = usize::try_from(x).unwrap();
            let y = usize::try_from(y).unwrap();
            data[x + y * width] = u8::try_from(c).unwrap();
        }
        Map { width, data }
    }
}

impl Map {
    fn get(&self, x: i64, y: i64) -> char {
        let Ok(x) = usize::try_from(x) else {
            return '#';
        };
        let Ok(y) = usize::try_from(y) else {
            return '#';
        };
        if x >= self.width {
            return '#';
        }
        self.data
            .get(x + y * self.width)
            .map(|c| char::from(*c))
            .unwrap_or('#')
    }

    fn iter(&self) -> impl Iterator<Item = ((usize, usize), char)> {
        self.data
            .iter()
            .enumerate()
            .map(|(i, c)| ((i % self.width, i / self.width), char::from(*c)))
    }

    fn insert(&mut self, x: i64, y: i64, c: char) {
        let x = usize::try_from(x).unwrap();
        let y = usize::try_from(y).unwrap();
        self.data[x + y * self.width] = u8::try_from(c).unwrap();
    }
}

fn get_constrained(map: &Map, x: i64, y: i64) -> Option<char> {
    // We'll convert directions to the set of '*#.' based on position
    let n = match map.get(x, y - 1) {
        '#' | 'J' | 'L' | '-' => '#',
        '|' | '7' | 'F' => '*',
        '.' => '.',
        c => panic!("unexpected character '{c}'"),
    };
    let s = match map.get(x, y + 1) {
        '#' | '7' | 'F' | '-' => '#',
        '|' | 'L' | 'J' => '*',
        '.' => '.',
        c => panic!("unexpected character '{c}'"),
    };
    let e = match map.get(x + 1, y) {
        '#' | 'L' | 'F' | '|' => '#',
        '7' | 'J' | '-' => '*',
        '.' => '.',
        c => panic!("unexpected character '{c}'"),
    };
    let w = match map.get(x - 1, y) {
        '#' | 'J' | '7' | '|' => '#',
        'F' | 'L' | '-' => '*',
        '.' => '.',
        c => panic!("unexpected character '{c}'"),
    };
    #[rustfmt::skip]
    let c = match (n, s, e, w) {
        // Any pattern with two blocked sides is solved
        ('#', '#',  _,   _ ) => '-',
        ('#',  _,  '#',  _ ) => '7',
        ('#',  _,   _,  '#') => 'F',
        ( _,  '#', '#',  _ ) => 'J',
        ( _,  '#',  _,  '#') => 'L',
        ( _,   _,  '#', '#') => '|',

        // Any pattern with two connected sides is also solved
        ( _,   _,  '*', '*')=> '-',
        ( _,  '*',  _,  '*')=> '7',
        ( _,  '*', '*',  _ )=> 'F',
        ('*',  _,   _,  '*')=> 'J',
        ('*',  _,  '*',  _ )=> 'L',
        ('*', '*',  _,   _ )=> '|',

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
    let mut map = Map::from(map);

    let mut next = BTreeSet::new();
    while !todo.is_empty() {
        next.clear();
        for &(x, y) in &todo {
            if map.get(x, y) != '.' {
                continue;
            }
            let Some(c) = get_constrained(&map, x, y) else {
                continue;
            };
            // New places to check are adjacent to modified tiles
            map.insert(x, y, c);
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
            s * (1 + y + x * 1000)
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
