use std::{
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    env, fs,
    io::{BufRead, BufReader},
    sync::{LazyLock, Mutex},
};

#[derive(Default)]
struct MazeState {
    mazes: Mutex<Vec<Vec<Vec<Vec<char>>>>>,
    dists: Mutex<HashMap<usize, HashMap<(usize, usize), usize>>>,
}

static MAZE_STATE: LazyLock<MazeState> = LazyLock::new(|| MazeState::default());

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let mazes: Vec<Vec<char>> = BufReader::new(f)
        .lines()
        .map_while(|x| {
            if let Ok(l) = x {
                Some(l.chars().collect())
            } else {
                None
            }
        })
        .collect();

    let mazes: Vec<Vec<Vec<char>>> = mazes
        .split(|s| s.is_empty())
        .map(|x| Vec::from(x))
        .collect();

    *MAZE_STATE.mazes.lock().unwrap() = mazes
        .iter()
        .map(|m| {
            let indices: Vec<usize> = (0..m[0].len())
                .filter(|&i| m.iter().all(|l| l[i] == '#'))
                .collect();

            indices
                .windows(2)
                .map(|x| m.iter().map(|l| l[x[0]..=x[1]].to_vec()).collect())
                .collect()
        })
        .collect();

    let mazes = MAZE_STATE.mazes.lock().unwrap();

    let value = mazes
        .iter()
        .map(|region| region.iter().map(solve_maze).sum::<usize>())
        .product::<usize>();

    println!("{value}");

    let value = mazes.iter().map(solve_mazes).product::<usize>();

    println!("{value}");
}

fn solve_maze(maze: &Vec<Vec<char>>) -> usize {
    solve_maze_from(maze, (1, 1))
}

fn solve_maze_from(maze: &Vec<Vec<char>>, from: (usize, usize)) -> usize {
    // println!("solve_maze_from(\n{maze:?}\n, {from:?})");
    let mut all_dists = MAZE_STATE.dists.lock().unwrap();
    let mut dists = all_dists.entry(maze.as_ptr() as usize).or_default();

    let d = dists.get(&from);
    if let Some(&x) = d {
        return x;
    }

    fill_dists(maze, &mut dists);
    return *dists.get(&from).unwrap();
}

fn get_exit(maze: &Vec<Vec<char>>) -> (usize, usize) {
    (maze.len() - 2, maze[0].len() - 2)
}

fn fill_dists(maze: &Vec<Vec<char>>, dists: &mut HashMap<(usize, usize), usize>) {
    /* BFS from maze exit */
    let mut q = VecDeque::<(usize, usize)>::new();
    let mut closed = HashSet::<(usize, usize)>::new();

    q.push_back(get_exit(maze));
    dists.insert(get_exit(maze), 0);

    while let Some(n) = q.pop_front() {
        // println!("{n:?}");
        let adjs: Vec<(usize, usize)> = [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .filter_map(|d| {
                if maze[(n.0 as i32 + d.0) as usize][(n.1 as i32 + d.1) as usize] != '#' {
                    Some(((n.0 as i32 + d.0) as usize, (n.1 as i32 + d.1) as usize))
                } else {
                    None
                }
            })
            .collect();

        for a in adjs {
            if closed.contains(&a) {
                continue;
            }

            q.push_back(a);
            dists.insert(a, dists.get(&n).unwrap() + 1);
        }

        closed.insert(n);
    }
}

// fn shortest_path(
//     maze: &Vec<Vec<char>>,
//     dists: &mut HashMap<(usize, usize), Option<usize>>,
//     from: (usize, usize),
//     to: (usize, usize),
// ) -> Option<usize> {
//     println!("shortest path from {from:?}");
//     if let Some(&x) = dists.get(&from) {
//         return x;
//     }
//
//     dists.insert(from, None);
//
//     let d: Option<usize>;
//     if maze[from.0][from.1] == '#' {
//         d = None;
//     } else if from == to {
//         d = Some(0);
//     } else {
//         let up = shortest_path(maze, dists, (from.0 - 1, from.1), to);
//         let down = shortest_path(maze, dists, (from.0 + 1, from.1), to);
//         let left = shortest_path(maze, dists, (from.0, from.1 - 1), to);
//         let right = shortest_path(maze, dists, (from.0, from.1 + 1), to);
//
//         d = [up, down, left, right]
//             .iter()
//             .filter_map(|&x| x)
//             .map(|x| x + 1)
//             .min();
//     }
//
//     dists.insert(from, d);
//     return d;
// }

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct MultiMazeNode(Vec<(usize, usize)>, usize);

impl Ord for MultiMazeNode {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.1, &self.0).cmp(&(other.1, &other.0))
    }
}

impl PartialOrd for MultiMazeNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn solve_mazes(mazes: &Vec<Vec<Vec<char>>>) -> usize {
    let mut visited: HashSet<Vec<(usize, usize)>> = HashSet::new();
    let mut dists: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();
    let mut q: BinaryHeap<Reverse<MultiMazeNode>> = BinaryHeap::new();
    let start: Vec<(usize, usize)> = (0..mazes.len()).map(|_| (1, 1)).collect();
    let dist = estimate_dist(mazes, &start);
    dists.insert(start.clone(), 0);
    q.push(Reverse(MultiMazeNode(start, dist)));

    while let Some(Reverse(n)) = q.pop() {
        if visited.contains(&n.0) {
            continue;
        }
        visited.insert(n.0.clone());

        if n.0.iter().all(|&x| x == get_exit(&mazes[0])) {
            return *dists.get(&n.0).unwrap();
        }

        let adjs = get_adjacents(mazes, &n.0);
        // println!("{:?} has adjs {:?}", n.0, adjs);

        for a in adjs {
            let g = dists.get(&n.0).unwrap() + 1;

            if let Some(&d) = dists.get(&a)
                && d <= g
            {
                continue;
            }

            dists.insert(a.clone(), g);

            q.push(Reverse(MultiMazeNode(
                a.clone(),
                g + estimate_dist(mazes, &a),
            )));
        }
    }

    panic!("Could not solve mazes {mazes:?}");
}

fn estimate_dist(mazes: &Vec<Vec<Vec<char>>>, from: &Vec<(usize, usize)>) -> usize {
    mazes
        .iter()
        .zip(from)
        .map(|(m, &p)| solve_maze_from(m, p))
        .max()
        .unwrap()
}

fn get_adjacents(
    mazes: &Vec<Vec<Vec<char>>>,
    node: &Vec<(usize, usize)>,
) -> HashSet<Vec<(usize, usize)>> {
    [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .iter()
        .map(|d| {
            mazes
                .iter()
                .zip(node)
                .map(|(m, &p)| {
                    if m[(p.0 as i32 + d.0) as usize][(p.1 as i32 + d.1) as usize] != '#' {
                        ((p.0 as i32 + d.0) as usize, (p.1 as i32 + d.1) as usize)
                    } else {
                        p
                    }
                })
                .collect()
        })
        .collect()
}
