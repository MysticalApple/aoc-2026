use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    env, fs,
};

/* Every room can be simplified to this diamond graph (. = vertex, representing each center
 * entrance/exit) with edge weights determined by its sub-rooms. Vertices of adjacent rooms
 * are connected with weight 1.
 *     .
 *    /|\
 *   .-+-.
 *    \|/
 *     .
 */

#[derive(Default, Debug, Clone)]
struct Diamond {
    up_down: Option<usize>,
    up_left: Option<usize>,
    up_right: Option<usize>,
    down_left: Option<usize>,
    down_right: Option<usize>,
    left_right: Option<usize>,
}

#[derive(Default, Debug)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<bool>>,
}

#[derive(Default, Debug)]
struct MazeState {
    rooms: HashMap<char, Room>,
    diamonds: HashMap<(char, u32), Diamond>,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::read_to_string(&args[1]).unwrap();

    let rooms: Vec<(char, Room)> = f
        .trim()
        .split("\n\n\n")
        .map(|r| {
            let r = r.split("\n\n").collect::<Vec<&str>>();

            let name = r[0].split("\"").nth(1).unwrap().chars().nth(0).unwrap();
            let recursive = r[1].split("\n").map(|l| l.chars().collect()).collect();
            let mundane = r[2]
                .split("\n")
                .map(|l| l.chars().map(|c| c != '#').collect())
                .collect();

            (name, Room { recursive, mundane })
        })
        .collect();

    let mut maze = MazeState::default();
    for r in rooms.into_iter() {
        maze.rooms.insert(r.0, r.1);
    }

    let top_diamond = maze.get_diamond('T', 9);

    println!("{:?}", top_diamond.left_right.unwrap());
}

impl MazeState {
    pub fn get_diamond(&mut self, room: char, level: u32) -> Diamond {
        if let Some(d) = self.diamonds.get(&(room, level)) {
            return d.clone();
        }

        let d = self.solve_room(room, level);
        self.diamonds.insert((room, level), d.clone());

        return d;
    }

    fn solve_room(&mut self, room: char, level: u32) -> Diamond {
        if level == 0 {
            let r = &self.rooms.get(&room).unwrap().mundane;
            return solve_mundane(r);
        }

        let room = &self.rooms.get(&room).unwrap().recursive.clone();
        let n = room.len();
        let mut adjs = vec![Vec::<(usize, usize)>::default(); 4 * n * n];

        for (r, l) in room.iter().enumerate() {
            for (c, &x) in l.iter().enumerate() {
                let diamond = self.get_diamond(x, level - 1);

                let up = 4 * (n * r + c);
                let down = up + 1;
                let left = up + 2;
                let right = up + 3;

                if let Some(d) = diamond.up_down {
                    adjs[up].push((down, d));
                    adjs[down].push((up, d));
                }

                if let Some(d) = diamond.up_left {
                    adjs[up].push((left, d));
                    adjs[left].push((up, d));
                }

                if let Some(d) = diamond.up_right {
                    adjs[up].push((right, d));
                    adjs[right].push((up, d));
                }

                if let Some(d) = diamond.down_left {
                    adjs[down].push((left, d));
                    adjs[left].push((down, d));
                }

                if let Some(d) = diamond.down_right {
                    adjs[down].push((right, d));
                    adjs[right].push((down, d));
                }

                if let Some(d) = diamond.left_right {
                    adjs[left].push((right, d));
                    adjs[right].push((left, d));
                }

                /* Link adjacent diamonds */

                if r > 0 {
                    adjs[up].push((down - 4 * n, 1));
                }

                if r < n - 1 {
                    adjs[down].push((up + 4 * n, 1));
                }

                if c > 0 {
                    adjs[left].push((left - 3, 1));
                }

                if c < n - 1 {
                    adjs[right].push((right + 3, 1));
                }
            }
        }

        let up = 4 * (n / 2);
        let down = 4 * (n * n - (n / 2) - 1) + 1;
        let left = 4 * n * (n / 2) + 2;
        let right = 4 * n * (n / 2 + 1) - 1;

        let up_dists = dijkstra_fill(&adjs, up);
        let down_dists = dijkstra_fill(&adjs, down);
        let left_dists = dijkstra_fill(&adjs, left);

        return Diamond {
            up_down: up_dists[down],
            up_left: up_dists[left],
            up_right: up_dists[right],
            down_left: down_dists[left],
            down_right: down_dists[right],
            left_right: left_dists[right],
        };
    }
}

fn dijkstra_fill(adjs: &Vec<Vec<(usize, usize)>>, start: usize) -> Vec<Option<usize>> {
    let mut dists = vec![None; adjs.len()];
    let mut visited = vec![false; adjs.len()];
    let mut q = BinaryHeap::<Reverse<(usize, usize)>>::new();

    dists[start] = Some(0);
    q.push(Reverse((0, start)));

    while let Some(Reverse((d, n))) = q.pop() {
        if visited[n] {
            /* faster to skip here than to de-duplicate when pushing to queue */
            continue;
        }
        visited[n] = true;
        for &(a, w) in adjs[n].iter() {
            if visited[a] {
                continue;
            }

            dists[a] = Some(dists[a].unwrap_or(usize::MAX).min(d + w));
            q.push(Reverse((d + w, a))); /* will get skipped if not min */
        }
    }

    // println!("{dists:?}");
    return dists;
}

fn solve_mundane(room: &Vec<Vec<bool>>) -> Diamond {
    let w = room[0].len();
    let h = room.len();

    let up = (0, w / 2);
    let down = (h - 1, w / 2);
    let left = (h / 2, 0);
    let right = (h / 2, w - 1);

    let up_dists = bfs_fill(room, up);
    let down_dists = bfs_fill(room, down);
    let left_dists = bfs_fill(room, left);

    return Diamond {
        up_down: up_dists[down.0][down.1],
        up_left: up_dists[left.0][left.1],
        up_right: up_dists[right.0][right.1],
        down_left: down_dists[left.0][left.1],
        down_right: down_dists[right.0][right.1],
        left_right: left_dists[right.0][right.1],
    };
}

fn bfs_fill(room: &Vec<Vec<bool>>, start: (usize, usize)) -> Vec<Vec<Option<usize>>> {
    let mut vecdef = Vec::<Option<usize>>::default();
    let mut q = VecDeque::<(usize, usize)>::new();
    let mut dists = vec![vec![None; room[0].len()]; room.len()];
    let mut visited = HashSet::<(usize, usize)>::new();

    visited.insert(start);
    dists[start.0][start.1] = Some(0);
    q.push_back(start);

    while let Some(p) = q.pop_front() {
        let d = dists[p.0][p.1].unwrap() + 1;
        for n in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let n = ((p.0 as isize + n.0) as usize, (p.1 as isize + n.1) as usize);
            if visited.contains(&n) {
                continue;
            }

            visited.insert(n);

            if let Some(x) = dists
                .get_mut(n.0)
                .unwrap_or(&mut vecdef) /* get necessarily None */
                .get_mut(n.1)
                && room[n.0][n.1]
            {
                *x = Some(d);
                q.push_back(n);
            }
        }
    }

    return dists;
}

// fn print_bfs(bfs: &Vec<Vec<Option<usize>>>) {
//     for r in bfs {
//         for c in r {
//             if let Some(x) = c {
//                 print!("{}", x);
//             } else {
//                 print!(".");
//             }
//         }
//         println!();
//     }
// }
