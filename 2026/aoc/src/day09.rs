use std::collections::{BTreeMap, BTreeSet};

struct Map {
    width: usize,
    data: Vec<u8>,
    bookmarks: Vec<usize>,
    placed: Vec<(i16, i16)>,
    unblocked_tile_count: usize,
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

impl From<BTreeMap<(i16, i16), char>> for Map {
    fn from(value: BTreeMap<(i16, i16), char>) -> Self {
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
        let unblocked_tile_count = data.iter().filter(|c| **c != b'#').count();
        Map {
            width,
            data,
            bookmarks: vec![],
            placed: vec![],
            unblocked_tile_count,
        }
    }
}

impl Map {
    fn get(&self, x: i16, y: i16) -> char {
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

    fn iter(&self) -> impl Iterator<Item = ((i16, i16), char)> {
        self.data.iter().enumerate().map(|(i, c)| {
            (
                (
                    i16::try_from(i % self.width).unwrap(),
                    i16::try_from(i / self.width).unwrap(),
                ),
                char::from(*c),
            )
        })
    }

    fn insert(&mut self, x: i16, y: i16, c: char) {
        self.placed.push((x, y));
        let x = usize::try_from(x).unwrap();
        let y = usize::try_from(y).unwrap();
        let pos = &mut self.data[x + y * self.width];
        assert_eq!(*pos, b'.');
        *pos = u8::try_from(c).unwrap();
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
                let x = usize::try_from(x).unwrap();
                let y = usize::try_from(y).unwrap();
                s * (1 + y + x * 1000)
            })
            .sum()
    }

    /// Solve fully-constrained map positions
    ///
    /// Returns the number of positions that changed, or the loop length (in an
    /// `Err` variant) if there's a loop in the graph.
    fn solve_constrained(&mut self) -> Result<usize, usize> {
        let mut todo = self
            .iter()
            .filter(|(_p, c)| *c == '.')
            .map(|(p, _c)| (None, p))
            .collect::<BTreeSet<(Option<Pos>, Pos)>>();

        let mut next = BTreeSet::new();
        let mut changed = 0;
        while !todo.is_empty() {
            next.clear();
            for &(prev, (x, y)) in &todo {
                if self.get(x, y) != '.' {
                    // If we have reconnected to a trace, then see if the walk
                    // is valid (not containing a loop).
                    if self.get(x, y) != '#'
                        && let Some(prev) = prev
                        && let Err(e) = walk_from(self, prev, (x, y))
                    {
                        return Err(e);
                    }
                    continue;
                }
                let Some(c) = self.is_constrained(x, y) else {
                    continue;
                };
                // New places to check are adjacent to modified tiles
                self.insert(x, y, c);
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    next.insert((Some((x, y)), (x + dx, y + dy)));
                }
                changed += 1;
            }
            std::mem::swap(&mut todo, &mut next);
        }
        Ok(changed)
    }

    /// Stores the current map state
    fn push(&mut self) {
        self.bookmarks.push(self.placed.len());
    }

    /// Restores to a map state stored with `push`
    fn pop(&mut self) {
        let n = self.bookmarks.pop().unwrap();
        while self.placed.len() > n {
            let (x, y) = self.placed.pop().unwrap();
            let x = usize::try_from(x).unwrap();
            let y = usize::try_from(y).unwrap();
            let pos = &mut self.data[x + y * self.width];
            assert_ne!(*pos, b'.');
            *pos = b'.';
        }
    }

    /// Returns an iterator over valid tiles that can be placed at a location
    ///
    /// # Panics
    /// If the location is not empty
    fn valid_tiles(
        &self,
        x: i16,
        y: i16,
    ) -> impl Iterator<Item = char> + use<> {
        assert_eq!(self.get(x, y), '.');

        // Bitflags indicating which tiles remain valid
        const NS: u8 = 1 << 0;
        const EW: u8 = 1 << 1;
        const NW: u8 = 1 << 2;
        const NE: u8 = 1 << 3;
        const SW: u8 = 1 << 4;
        const SE: u8 = 1 << 5;

        let mut invalid = 0;
        // North
        invalid |= match self.get(x, y - 1) {
            '#' | 'J' | 'L' | '-' => NS | NW | NE,
            '|' | '7' | 'F' => EW | SW | SE,
            '.' => 0,
            c => panic!("unexpected character '{c}'"),
        };
        // South
        invalid |= match self.get(x, y + 1) {
            '#' | '7' | 'F' | '-' => NS | SE | SW,
            '|' | 'L' | 'J' => EW | NW | NE,
            '.' => 0,
            c => panic!("unexpected character '{c}'"),
        };
        // East
        invalid |= match self.get(x + 1, y) {
            '#' | 'L' | 'F' | '|' => EW | NE | SE,
            '7' | 'J' | '-' => NS | NW | SW,
            '.' => 0,
            c => panic!("unexpected character '{c}'"),
        };
        // West
        invalid |= match self.get(x - 1, y) {
            '#' | 'J' | '7' | '|' => EW | NW | SW,
            'F' | 'L' | '-' => NS | NE | SE,
            '.' => 0,
            c => panic!("unexpected character '{c}'"),
        };

        (0..6)
            .filter(move |i| invalid & (1 << i) == 0)
            .map(|i| match i {
                0 => '|', // NS
                1 => '-', // EW
                2 => 'J', // NW
                3 => 'L', // NE
                4 => '7', // SW
                5 => 'F', // SE
                _ => unreachable!(),
            })
    }

    /// Solve for a fully-constrained point on the map
    fn is_constrained(&self, x: i16, y: i16) -> Option<char> {
        let mut iter = self.valid_tiles(x, y);
        // Return `None` if there are no valid tiles
        let i = iter.next()?;
        // Return `None` if there are multiple valid tiles
        if iter.next().is_none() { Some(i) } else { None }
    }
}

/// Finds a starting point as a tuple of `(prev, pos, options)`
type Pos = (i16, i16);

fn offsets(c: char) -> [(i16, i16, &'static str); 2] {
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

/// Finds an empty square at the end of a trace
///
/// `prev` must be a trace; `pos` may be empty or blocked
///
/// Returns either a new position as `(prev, pos)` or a loop length
///
/// # Panics
/// If the map is trivially invalid (contains traces which hit a wall)
fn walk_from(
    map: &Map,
    mut prev: Pos,
    mut pos: Pos,
) -> Result<(Pos, Pos), usize> {
    let start = pos;
    assert!(matches!(
        map.get(prev.0, prev.1),
        '|' | '-' | '7' | 'J' | 'F' | 'L',
    ));
    let mut steps = 1;
    loop {
        let c = map.get(pos.0, pos.1);
        if c == '.' {
            return Ok((prev, pos)); // found an empty spot
        } else if c == '#' {
            panic!("map contains a trace that hits a wall");
        }
        for (dx, dy, _c) in offsets(map.get(pos.0, pos.1)) {
            let next = (pos.0 + dx, pos.1 + dy);
            if next != prev {
                if next == start {
                    return Err(steps); // loop detected
                }
                prev = pos;
                pos = next;
                break;
            }
        }
        steps += 1;
    }
}

pub fn solve(s: &str) -> (usize, usize) {
    let mut map = BTreeMap::new();
    for (y, line) in s.lines().enumerate() {
        let y = i16::try_from(y).unwrap();
        for (x, c) in line.chars().enumerate() {
            let x = i16::try_from(x).unwrap();
            map.insert((x, y), c);
        }
    }
    let mut map = Map::from(map);
    map.solve_constrained().expect("no loop");
    let part1 = map.score();

    // We are going to do speculative evaluation, where we test all possible
    // tiles for each empty position and see if all-but-one produce a globally
    // invalid map.
    let mut prev_target_count = None;
    loop {
        let targets = map
            .iter()
            .filter(|(_p, c)| *c == '.')
            .map(|(p, _c)| p)
            .collect::<Vec<_>>();
        if prev_target_count.is_some_and(|t| t == targets.len()) {
            panic!("could not make progress on map\n{map}");
        }
        prev_target_count = Some(targets.len());
        if targets.is_empty() {
            break;
        }
        let mut to_place = vec![];
        for t in targets {
            let mut valid_count = 0;
            let mut valid_t = None;
            for c in map.valid_tiles(t.0, t.1) {
                map.push();
                map.insert(t.0, t.1, c);
                // This can be a valid character if either adding it does not
                // produce a loop, or it produces a loop and the whole map is
                // filled.
                let valid = match map.solve_constrained() {
                    Ok(_) => true,
                    Err(steps) => steps == map.unblocked_tile_count,
                };
                if valid {
                    valid_count += 1;
                    valid_t = Some(c);
                }
                map.pop();
            }
            if valid_count == 1 {
                let tile = valid_t.unwrap();
                to_place.push((t, tile));
            }
        }
        for (p, tile) in to_place {
            assert!(map.valid_tiles(p.0, p.1).find(|c| *c == tile).is_some());
            map.insert(p.0, p.1, tile);
        }
        let _ = map.solve_constrained();
    }

    (part1, map.score())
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
