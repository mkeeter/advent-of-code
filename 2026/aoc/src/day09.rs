use std::collections::{BTreeMap, BTreeSet};

struct Map {
    width: usize,
    data: Vec<u8>,
}

impl std::fmt::Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, c) in self.data.iter().enumerate() {
            if i > 0 && i.is_multiple_of(self.width) {
                writeln!(f)?;
            }
            write!(
                f,
                "{}",
                match char::from(*c) {
                    '-' => '━',
                    '|' => '┃',
                    '7' => '┓',
                    'F' => '┏',
                    'J' => '┛',
                    'L' => '┗',
                    '#' => '▒',
                    '.' => '·',
                    c => panic!("invalid char {c}"),
                }
            )?;
        }
        Ok(())
    }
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

    fn score(&self) -> usize {
        self.iter()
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
            .sum()
    }
}

/// Solve for a fully-constrained point on the map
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

/// Finds a starting point as a tuple of `(prev, pos, options)`
type Pos = (i64, i64);
fn find_start(map: &Map) -> Option<(Pos, Pos, &'static str)> {
    for ((x, y), c) in map.iter() {
        if c != '.' {
            continue;
        }
        let x = i64::try_from(x).unwrap();
        let y = i64::try_from(y).unwrap();
        if matches!(map.get(x - 1, y), '-' | 'L' | 'F') {
            return Some(((x - 1, y), (x, y), "-J7"));
        }
        if matches!(map.get(x + 1, y), '-' | 'J' | '7') {
            return Some(((x + 1, y), (x, y), "-LF"));
        }
        if matches!(map.get(x, y - 1), '|' | '7' | 'F') {
            return Some(((x + 1, y), (x, y), "-JL"));
        }
        if matches!(map.get(x, y + 1), '|' | 'J' | 'L') {
            return Some(((x + 1, y), (x, y), "-7F"));
        }
    }
    None
}

fn offsets(c: char) -> [(i64, i64, &'static str); 2] {
    match c {
        '|' => [(0, 1, "JL|"), (0, -1, "7F|")],
        '-' => [(1, 0, "7J-"), (-1, 0, "FL-")],
        '7' => [(-1, 0, "FL-"), (0, 1, "JL|")],
        'J' => [(-1, 0, "FL-"), (0, -1, "7F|")],
        'F' => [(1, 0, "7J-"), (0, 1, "JL|")],
        'L' => [(1, 0, "7J-"), (0, -1, "7F|")],
        _ => panic!("invalid character 'c'"),
    }
}

fn walk_from(
    map: &Map,
    mut prev: Pos,
    mut pos: Pos,
    mut cs: &'static str,
) -> Option<(Pos, Pos, &'static str)> {
    let start = pos;
    loop {
        println!("    walking {prev:?} {pos:?}");
        let c = map.get(pos.0, pos.1);
        if c == '.' {
            return Some((prev, pos, cs)); // found an empty spot
        } else if c == '#' {
            println!("    bonk!");
            return None; // walked into a wall
        }
        for (dx, dy, c) in offsets(map.get(pos.0, pos.1)) {
            let next = (pos.0 + dx, pos.1 + dy);
            if next != prev {
                if next == start {
                    println!("    looooop!");
                    return None; // loop detected
                }
                prev = pos;
                pos = next;
                cs = c;
                break;
            }
        }
    }
}

fn solve_from(
    map: &mut Map,
    prev: Pos,
    pos: Pos,
    cs: &'static str,
    remaining: usize,
) -> bool {
    println!("{remaining}:\n{map}");
    if remaining == 0 {
        return true;
    }

    match map.get(pos.0, pos.1) {
        '.' => (), // great!
        '#' => {
            println!("  hit a wall");
            return false; // hit a wall, bad
        }
        c @ ('|' | '-' | '7' | 'J' | 'F' | 'L') => {
            if !offsets(c)
                .into_iter()
                .any(|(ox, oy, _)| ox == prev.0 - pos.0 && oy == prev.1 - pos.1)
            {
                println!("  incompatible tile");
                return false;
            }

            if let Some((prev, pos, cs)) = walk_from(map, prev, pos, cs) {
                println!("  ehh I'm walking here");
                return solve_from(map, prev, pos, cs, remaining);
            } else {
                println!("  loop detected");
                return false;
            }
        }
        c => panic!("invalid character {c}"),
    }
    let forced = get_constrained(map, pos.0, pos.1);
    for c in cs.chars() {
        // If we have a forced character, then skip other options
        if forced.is_some_and(|f| f != c) {
            continue;
        }
        map.insert(pos.0, pos.1, c);
        for (dx, dy, cs) in offsets(c) {
            let next = (pos.0 + dx, pos.1 + dy);
            if next != prev && solve_from(map, pos, next, cs, remaining - 1) {
                return true;
            }
        }

        // undo
        map.insert(pos.0, pos.1, '.');
    }
    false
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

    let part1 = map.score();

    if let Some((prev, start, cs)) = find_start(&map) {
        let empty_squares = map.iter().filter(|(_, c)| *c == '.').count();
        let solved = solve_from(&mut map, prev, start, cs, empty_squares);
        assert!(solved);
    }
    let part2 = map.score();

    (part1, part2)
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
            .1,
            2663193
        );
    }
}
