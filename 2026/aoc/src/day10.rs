use std::collections::{BTreeMap, HashMap, HashSet, VecDeque, hash_map::Entry};

/// 2D position
type Pos = (i8, i8);

fn bfs(map: &HashMap<Pos, char>, pos: Pos) -> HashMap<Pos, usize> {
    let mut todo = VecDeque::new();
    let mut seen = HashMap::new();
    todo.push_back((pos.0, pos.1, 0)); // pos.x, pos.y, distance
    while let Some((px, py, distance)) = todo.pop_front() {
        if map.get(&(px, py)).cloned() == Some('#') {
            continue; // hit a wall
        }
        match seen.entry((px, py)) {
            Entry::Vacant(v) => {
                v.insert(distance);
            }
            Entry::Occupied(o) => {
                assert!(*o.get() <= distance);
                continue;
            }
        }
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            todo.push_back((px + dx, py + dy, distance + 1));
        }
    }
    seen
}

/// Finds a reachable shelter from the given starting position
///
/// Returns a `(shelter position, distance)` tuple
fn find_shelter_from(map: &HashMap<Pos, char>, pos: Pos) -> (Pos, usize) {
    let seen = bfs(map, pos);
    let mut found = None;
    for ((x, y), d) in seen {
        if map.get(&(x, y)).cloned() == Some('S') {
            assert!(found.is_none(), "multiple shelters");
            found = Some(((x, y), d));
        }
    }
    found.expect("could not find a shelter from {pos:?}")
}

fn solve_one(map: &HashMap<Pos, char>) -> usize {
    let mut bots = map
        .iter()
        .filter(|(_, c)| **c == '@')
        .map(|(p, _)| *p)
        .collect::<Vec<_>>();
    bots.sort(); // determinism
    let mut sum = 0;
    for p in bots {
        let (_, dist) = find_shelter_from(map, p);
        sum += dist;
    }
    sum
}

fn solve_broadcast(map: &HashMap<Pos, char>) -> usize {
    let mut bots = map
        .iter()
        .filter(|(_, c)| **c == '@')
        .map(|(p, _)| *p)
        .collect::<Vec<_>>();
    bots.sort(); // determinism

    // List of target shelters, one per bot
    let targets = bots
        .iter()
        .map(|p| find_shelter_from(map, *p).0)
        .collect::<Vec<_>>();

    // Distance-to-shelter maps, for scoring states
    let distances = targets.iter().map(|p| bfs(map, *p)).collect::<Vec<_>>();

    // The score of a position is the maximum distance any single bot has to
    // travel to reach its shelter, based on the shelter BFS.  This is a minimum
    // bound, so it can be use for A*-style search.
    let score = |bots: &[(i8, i8)]| -> usize {
        assert_eq!(bots.len(), distances.len());
        distances
            .iter()
            .zip(bots.iter())
            .map(|(d, p)| d[p])
            .max()
            .unwrap_or(0)
    };

    // Bucket by minimum bound (steps + score),
    // storing a list of tuples of `(steps, bots)`
    let mut todo: BTreeMap<usize, Vec<(usize, Vec<Pos>)>> = BTreeMap::new();
    let mut seen = HashSet::new();
    todo.entry(score(&bots)).or_default().push((0, bots));
    while let Some(mut f) = todo.first_entry() {
        let stack = f.get_mut();
        let (step, bots) = stack.pop().expect("stacks must not be empty");
        if stack.is_empty() {
            f.remove();
        }
        if !seen.insert(bots.clone()) {
            continue;
        }
        for (dx, dy) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
            let mut bots = bots.clone();
            let mut changed = false;
            for p in bots.iter_mut() {
                let n = (p.0 + dx, p.1 + dy);
                if map.get(&n).cloned() != Some('#') {
                    *p = n;
                    changed = true;
                }
            }
            if changed {
                let score = score(&bots);
                let step = step + 1;
                if score == 0 {
                    return step;
                } else if !seen.contains(&bots) {
                    todo.entry(score + step).or_default().push((step, bots));
                }
            }
        }
    }
    panic!("unsolveable")
}

pub fn solve(s: &str) -> (usize, usize) {
    let mut y = 0i8;
    let mut maps = vec![];
    let mut map = HashMap::new();
    for line in s.lines() {
        if line.is_empty() {
            maps.push(std::mem::take(&mut map));
            y = 0
        } else {
            for (x, c) in line.chars().enumerate() {
                if c == '.' {
                    continue;
                } else {
                    map.insert((i8::try_from(x).unwrap(), y), c);
                }
            }
            y += 1;
        }
    }
    maps.push(map);
    let part1: usize = maps.iter().map(solve_one).product();
    let part2: usize = maps.iter().map(solve_broadcast).product();

    (part1, part2)
}

#[cfg(test)]
mod test {
    use super::*;
    use indoc::indoc;

    const EXAMPLE: &str = indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
    "};

    #[test]
    fn part1() {
        assert_eq!(solve(EXAMPLE).0, 48384);
    }

    #[test]
    fn part2() {
        assert_eq!(solve(EXAMPLE).1, 21 * 16 * 34);
    }
}
