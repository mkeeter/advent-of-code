use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

/// Strong data type for node in the light graph
#[derive(Copy, Clone, Debug, Hash, Eq, PartialEq, PartialOrd, Ord)]
pub struct Node(usize);

impl std::str::FromStr for Node {
    type Err = std::num::ParseIntError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<usize>().map(Self)
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// Type for a graph of nodes
type Graph = HashMap<Node, HashSet<Node>>;

/// BFS data, which is a map from node to distance (from a starting location)
type Bfs = HashMap<Node, usize>;

/// Build a BFS graph from the given starting position
fn bfs(start: Node, edges: &Graph) -> Bfs {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    while let Some((node, d)) = queue.pop_front() {
        match dist.entry(node) {
            Entry::Occupied(..) => continue,
            Entry::Vacant(v) => {
                v.insert(d);
            }
        }
        for &e in edges[&node].iter() {
            queue.push_back((e, d + 1));
        }
    }
    dist
}

pub fn solve(s: &str) -> (Node, String) {
    solve_with_pins(
        s,
        &[
            (Node(1), (47, 30)),
            (Node(2), (29, 59)),
            (Node(3), (56, 35)),
        ],
        Node(2026),
    )
}

fn solve_with_pins(
    s: &str,
    pins: &[(Node, (i64, i64))],
    target: Node,
) -> (Node, String) {
    let mut edges: Graph = HashMap::new();
    for line in s.trim().lines() {
        let mut iter = line.split('-');
        let start: Node = iter.next().unwrap().parse().unwrap();
        let rest = iter.next().unwrap();
        for end in rest.split(',') {
            let end = end.parse().unwrap();
            edges.entry(start).or_default().insert(end);
            edges.entry(end).or_default().insert(start);
        }
    }

    // Find the length of the square
    let side = (edges.len() as f32).sqrt();
    assert_eq!(side % 1.0, 0.0);
    let side = side as usize;

    // Pick a corner, taking the `min` to undo HashMap randomization
    let corner_a = edges
        .iter()
        .filter(|(_node, edges)| edges.len() == 2)
        .map(|(c, _e)| *c)
        .min()
        .unwrap();

    // Pick a second corner, based on square side length
    let corner_a_bfs = bfs(corner_a, &edges);
    let corner_b = *corner_a_bfs
        .iter()
        .filter(|(c, d)| **d == side - 1 && edges[c].len() == 2)
        .min() // undo HashMap randomization
        .unwrap()
        .0;
    let corner_b_bfs = bfs(corner_b, &edges);

    // Find (x, y) position from our two corners
    let side = i64::try_from(side).unwrap();
    let pos = |node| {
        let da = i64::try_from(corner_a_bfs[&node]).unwrap();
        let db = i64::try_from(corner_b_bfs[&node]).unwrap();
        let y = (da + db - side + 1) / 2;
        let x = da - y;
        (x, y)
    };
    // The center is the point at (side / 2, side / 2)
    let part1 = *edges
        .keys()
        .find(|n| pos(**n) == (side / 2, side / 2))
        .unwrap();

    // We want to solve for a rigid transform:
    //
    //      x' = a*x + b*y + dx
    //      y' = c*x + d*y + dy
    //
    // We'll check all eight rotation/reflections, and find one for which dx and
    // dy are consistent across all pinned points
    let mut part2 = None;
    for [a, b, c, d] in
        &[[1, 0, 0, 1], [0, -1, 1, 0], [-1, 0, 0, -1], [0, 1, -1, 0]]
    {
        for reflect in [-1, 1] {
            let a = a * reflect;
            let b = b * reflect;
            let mut offset = None;
            let mut okay = true;
            for (p, (px, py)) in pins {
                let (gx, gy) = pos(*p);
                let dx = a * gx + b * gy - px;
                let dy = c * gx + d * gy - py;
                okay &= offset.is_none_or(|o| o == (dx, dy));
                offset = Some((dx, dy));
            }
            if okay && let Some((dx, dy)) = offset {
                assert!(part2.is_none(), "multiple valid transforms");
                let (gx, gy) = pos(target);
                part2 = Some((a * gx + b * gy - dx, c * gx + d * gy - dy));
            }
        }
    }
    let part2 = part2.expect("no correct transform found");

    (part1, format!("{},{}", part2.0, part2.1))
}

#[cfg(test)]
mod test {
    use super::{Node, solve_with_pins};

    const EXAMPLE: &str = indoc::indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    fn solve() -> (Node, String) {
        solve_with_pins(
            EXAMPLE,
            &[
                (Node(1), (11, 20)),
                (Node(2), (10, 22)),
                (Node(3), (12, 20)),
            ],
            Node(7),
        )
    }

    #[test]
    fn part1() {
        assert_eq!(solve().0, Node(6));
    }

    #[test]
    fn part2() {
        assert_eq!(solve().1, "12,22");
    }
}
