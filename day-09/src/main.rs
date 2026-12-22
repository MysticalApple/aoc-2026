use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
    io::{BufRead, BufReader},
};

#[derive(Debug, PartialEq, Clone, Copy)]
struct Chain {
    head_a: (i32, i32),
    head_b: (i32, i32),
    len: usize,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let mut circuit: Vec<Vec<char>> = BufReader::new(f)
        .lines()
        .map_while(|x| {
            if let Ok(l) = x {
                Some(l.chars().collect())
            } else {
                None
            }
        })
        .collect();

    loop {
        let new_circuit = fix_step(&circuit);
        if circuit == new_circuit {
            break;
        }

        circuit = new_circuit;
    }

    print_circuit(&circuit);
    println!("Print time: {}", get_print_time(&circuit));
    // println!("Unknowns: {}", count_unknowns(&circuit));

    /* Part 2 */
    println!();

    // println!("{:?}", nodes);
    // print_adjs(&adjs);

    let mut adjs = make_adj_list(&circuit);
    // println!("Nodes: {:?}", adjs.len());

    /* Using the deductive rules from Alexander Hertel's Stonecarver algorithm for Hamiltonian cycles
     * presented here: https://www.cs.utoronto.ca/~ahertel/WebPageFiles/Papers/MastersThesis10.pdf */
    let mut chains = find_chains(&mut adjs);
    prune_graph(&mut adjs, &mut chains);

    // println!("{} chains: {:?}", chains.len(), chains);
    circuit = make_circ_from_adj_list((circuit.len(), circuit[0].len()), &adjs);
    print_circuit(&circuit);

    println!("Print time: {}", get_print_time(&circuit));
}

fn make_adj_list(circ: &Vec<Vec<char>>) -> HashMap<(i32, i32), Vec<((i32, i32), bool)>> {
    let h = circ.len();
    let w = circ[0].len();
    let n_nodes = w * h;
    let mut adjs = HashMap::with_capacity(n_nodes);

    for r in 0..h as i32 {
        for c in 0..w as i32 {
            let x = circ_get(circ, r, c);
            let up = circ_get(circ, r - 1, c);
            let down = circ_get(circ, r + 1, c);
            let left = circ_get(circ, r, c - 1);
            let right = circ_get(circ, r, c + 1);

            let a = adjs.entry((r, c)).or_insert(Vec::new());
            if x == '#' {
                continue;
            };

            let (conn_up, conn_down, conn_left, conn_right) =
                possible_edges(x, up, down, left, right);

            if conn_up {
                a.push(((r - 1, c), false));
            }
            if conn_down {
                a.push(((r + 1, c), false));
            }
            if conn_left {
                a.push(((r, c - 1), false));
            }
            if conn_right {
                a.push(((r, c + 1), false));
            }
        }
    }

    return adjs;
}

fn get_circ_char(adjs: &HashMap<(i32, i32), Vec<((i32, i32), bool)>>, r: i32, c: i32) -> char {
    let a = adjs.get(&(r, c)).unwrap();

    if a.len() == 0 {
        return '#';
    } else if a.len() == 1 {
        panic!("only 1 adjacency on node {:?}", (r, c));
    } else if a.len() == 2 {
        let up = a.contains(&((r - 1, c), true));
        let down = a.contains(&((r + 1, c), true));
        let left = a.contains(&((r, c - 1), true));
        let right = a.contains(&((r, c + 1), true));

        return match (up, down, left, right) {
            (true, true, false, false) => '|',
            (false, false, true, true) => '-',
            (true, false, true, false) => 'J',
            (true, false, false, true) => 'L',
            (false, true, true, false) => '7',
            (false, true, false, true) => 'F',
            _ => panic!("invalid adjacencies on node {:?}: {:?}", (r, c), a),
        };
    }

    return '.';
}

fn make_circ_from_adj_list(
    shape: (usize, usize),
    adjs: &HashMap<(i32, i32), Vec<((i32, i32), bool)>>,
) -> Vec<Vec<char>> {
    Vec::from_fn(shape.0, |r| {
        Vec::from_fn(shape.1, |c| get_circ_char(adjs, r as i32, c as i32))
    })
}

fn find_chains(adjs: &mut HashMap<(i32, i32), Vec<((i32, i32), bool)>>) -> Vec<Chain> {
    let mut chains = Vec::new();
    let mut checked: HashSet<(i32, i32)> = HashSet::with_capacity(adjs.len());

    let nodes: Vec<(i32, i32)> = adjs.keys().copied().collect();
    for n in nodes {
        if checked.contains(&n) {
            continue;
        }

        checked.insert(n);

        let a = adjs.get(&n).unwrap();
        if a.len() != 2 {
            continue;
        }

        // println!("Starting chain at {:?}", n);

        let n1 = a[0].0;
        let n2 = a[1].0;
        let e1 = (n, n1);
        let e2 = (n, n2);

        force_edge(adjs, e1);
        force_edge(adjs, e2);

        let mut q: VecDeque<(i32, i32)> = VecDeque::new();

        q.push_back(n1);
        q.push_back(n2);

        let mut len = 1;
        let mut heads: [Option<(i32, i32)>; 2] = [None, None];
        while let Some(n) = q.pop_front() {
            checked.insert(n);
            len += 1;

            // println!("Growing chain to {:?}", n);
            let a = adjs.get(&n).unwrap().clone();
            if a.len() != 2 {
                /* found head */
                if !heads[0].is_some() {
                    heads[0] = Some(n);
                } else if !heads[1].is_some() {
                    heads[1] = Some(n);
                } else {
                    panic!();
                }
                continue;
            }

            for e in a.iter().filter(|&&x| !x.1) {
                force_edge(adjs, (n, e.0));
                q.push_back(e.0)
            }
        }

        chains.push(Chain {
            head_a: heads[0].unwrap(),
            head_b: heads[1].unwrap(),
            len: len,
        });
    }

    return chains;
}

fn prune_graph(adjs: &mut HashMap<(i32, i32), Vec<((i32, i32), bool)>>, chains: &mut Vec<Chain>) {
    let mut changed = true;
    while changed {
        changed = false;

        /* Run head-hunter */
        for c in chains.iter() {
            let a = adjs.get(&c.head_a).unwrap();
            if a.iter().find(|&&x| x.0 == c.head_b).is_some() {
                // println!("head-hunter pruning {:?}-{:?}", c.head_a, c.head_b);
                changed = true;
                delete_edge(adjs, (c.head_a, c.head_b));
            }
        }

        /* Run lightning */
        let mut changed_lightning = true;
        while changed_lightning {
            changed_lightning = false;
            let mut i = 0;
            'chains: while i < chains.len() {
                let mut c = chains[i].clone();

                for mut h in [c.head_a, c.head_b] {
                    let a = adjs.get(&h).unwrap();
                    if a.len() == 2 {
                        if let Some(e) = a.iter().find(|e| !e.1) {
                            changed = true;
                            changed_lightning = true;
                            // println!("growing {:?} to {:?}", c, e.0);
                            let e = (h, e.0);
                            force_edge(adjs, e);

                            if h == chains[i].head_a {
                                chains[i].head_a = e.1;
                                c.head_a = e.1;
                            } else {
                                chains[i].head_b = e.1;
                                c.head_b = e.1
                            }
                            h = e.1;

                            chains[i].len += 1;
                            c.len += 1;
                        }
                    }

                    if merge_chains(chains, h, Some(i)) {
                        changed = true;
                        changed_lightning = true;
                        continue 'chains;
                    };
                }

                i += 1;
            }
        }

        /* Lightning on non-heads */
        let nodes: Vec<(i32, i32)> = adjs.keys().cloned().collect();
        for n in nodes {
            let a = adjs.get(&n).cloned().unwrap();
            if a.len() != 2 {
                continue;
            }

            if a[0].1 && a[1].1 {
                /* Both are forced, inside chain already. */
                continue;
            }

            if a[0].1 || a[1].1 {
                /* One forced edge, new head from previous iteration, will get handled in next round
                 * of chain lightning */
                continue;
            }

            let new_chain = Chain {
                head_a: a[0].0,
                head_b: a[1].0,
                len: 3,
            };

            force_edge(adjs, (n, a[0].0));
            force_edge(adjs, (n, a[1].0));

            chains.push(new_chain);

            for h in [new_chain.head_a, new_chain.head_b] {
                merge_chains(chains, h, None);
            }
        }
    }
}

fn merge_chains(chains: &mut Vec<Chain>, head: (i32, i32), idx: Option<usize>) -> bool {
    let i = idx.unwrap_or_else(|| {
        chains
            .iter()
            .enumerate()
            .find(|(_, x)| x.head_a == head || x.head_b == head)
            .unwrap()
            .0
    });

    let c1: Chain = chains[i];
    let c2 = chains
        .iter_mut()
        .find(|x| **x != c1 && (x.head_a == head || x.head_b == head));

    if c2.is_none() {
        return false;
    }

    // println!("merging {:?} and {:?}", c1, c2);

    let c2 = c2.unwrap();
    let h_merge = if c2.head_a == head {
        &mut c2.head_a
    } else {
        &mut c2.head_b
    };
    *h_merge = if c1.head_a == head {
        c1.head_b
    } else {
        c1.head_a
    };
    c2.len += c1.len - 1;

    // println!("result: {:?}", c2);

    chains.swap_remove(i);

    return true;
}

fn force_edge(
    adjs: &mut HashMap<(i32, i32), Vec<((i32, i32), bool)>>,
    edge: ((i32, i32), (i32, i32)),
) {
    let (a, b) = edge;

    let a_list = adjs.get_mut(&a).unwrap();
    let a_indx = a_list.iter().position(|&x| x.0 == b).unwrap();
    a_list[a_indx].1 = true;

    if a_list.iter().filter(|x| x.1).count() == 2 {
        let prunes: Vec<((i32, i32), (i32, i32))> = a_list
            .iter()
            .filter_map(|x| if !x.1 { Some((a, x.0)) } else { None })
            .collect();
        for e in prunes {
            delete_edge(adjs, e);
        }
    }

    let b_list = adjs.get_mut(&b).unwrap();
    let b_indx = b_list.iter().position(|&x| x.0 == a).unwrap();
    b_list[b_indx].1 = true;

    if b_list.iter().filter(|x| x.1).count() == 2 {
        let prunes: Vec<((i32, i32), (i32, i32))> = b_list
            .iter()
            .filter_map(|x| if !x.1 { Some((b, x.0)) } else { None })
            .collect();
        for e in prunes {
            delete_edge(adjs, e);
        }
    }
}

fn delete_edge(
    adjs: &mut HashMap<(i32, i32), Vec<((i32, i32), bool)>>,
    edge: ((i32, i32), (i32, i32)),
) {
    let (a, b) = edge;

    let a_list = adjs.get_mut(&a).unwrap();
    let a_indx = a_list.iter().position(|&x| x.0 == b).unwrap();
    a_list.swap_remove(a_indx);

    let b_list = adjs.get_mut(&b).unwrap();
    let b_indx = b_list.iter().position(|&x| x.0 == a).unwrap();
    b_list.swap_remove(b_indx);
}

fn fix_step(circ: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let mut c_step = circ.clone();

    for i in 0..circ.len() as i32 {
        for j in 0..circ[0].len() as i32 {
            if circ_get(circ, i, j) != '.' {
                continue;
            }

            let up = circ_get(circ, i - 1, j);
            let down = circ_get(circ, i + 1, j);
            let left = circ_get(circ, i, j - 1);
            let right = circ_get(circ, i, j + 1);

            c_step[i as usize][j as usize] = get_fix(up, down, left, right);
        }
    }

    c_step
}

fn get_print_time(circ: &Vec<Vec<char>>) -> u64 {
    circ.iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, x)| trace_time(*x) * (1 + i as u64 + 1000 * j as u64))
                .sum::<u64>()
        })
        .sum::<u64>()
}

fn print_circuit(circ: &Vec<Vec<char>>) {
    for l in circ.iter() {
        println!("{}", l.into_iter().collect::<String>())
    }
}

// fn count_obstructions(circ: &Vec<Vec<char>>) -> usize {
//     circ.iter()
//         .map(|row| row.iter().filter(|&&x| x == '#').count())
//         .sum::<usize>()
// }
//
// fn count_unknowns(circ: &Vec<Vec<char>>) -> usize {
//     circ.iter()
//         .map(|row| row.iter().filter(|&&x| x == '.').count())
//         .sum::<usize>()
// }

fn possible_edges(
    center: char,
    up: char,
    down: char,
    left: char,
    right: char,
) -> (bool, bool, bool, bool) {
    match center {
        '|' => return (true, true, false, false),
        '-' => return (false, false, true, true),
        'J' => return (true, false, true, false),
        'L' => return (true, false, false, true),
        '7' => return (false, true, true, false),
        'F' => return (false, true, false, true),
        '.' => {}

        /* '#' */
        _ => return (false, false, false, false),
    }

    let mut conn_up = must_connect_down(up);
    let mut conn_down = must_connect_up(down);
    let mut conn_left = must_connect_right(left);
    let mut conn_right = must_connect_left(right);

    if conn_up as i32 + conn_down as i32 + conn_left as i32 + conn_right as i32 >= 2 {
        return (conn_up, conn_down, conn_left, conn_right);
    }

    conn_up |= can_connect_down(up);
    conn_down |= can_connect_up(down);
    conn_left |= can_connect_right(left);
    conn_right |= can_connect_left(right);

    (conn_up, conn_down, conn_left, conn_right)
}

fn get_fix(up: char, down: char, left: char, right: char) -> char {
    if must_connect_down(up) && must_connect_up(down)
        || !can_connect_right(left) && !can_connect_left(right)
    {
        return '|';
    }

    if must_connect_down(up) && must_connect_right(left)
        || !can_connect_up(down) && !can_connect_left(right)
    {
        return 'J';
    }

    if must_connect_down(up) && must_connect_left(right)
        || !can_connect_up(down) && !can_connect_right(left)
    {
        return 'L';
    }

    if must_connect_up(down) && must_connect_right(left)
        || !can_connect_down(up) && !can_connect_left(right)
    {
        return '7';
    }

    if must_connect_up(down) && must_connect_left(right)
        || !can_connect_down(up) && !can_connect_right(left)
    {
        return 'F';
    }

    if must_connect_right(left) && must_connect_left(right)
        || !can_connect_down(up) && !can_connect_up(down)
    {
        return '-';
    }

    '.'
}

fn circ_get(circ: &Vec<Vec<char>>, r: i32, c: i32) -> char {
    if r < 0 || r >= circ.len() as i32 {
        return '#';
    }

    if c < 0 || c >= circ[0].len() as i32 {
        return '#';
    }

    circ[r as usize][c as usize]
}

fn must_connect_down(x: char) -> bool {
    x == '|' || x == '7' || x == 'F'
}

fn must_connect_up(x: char) -> bool {
    x == '|' || x == 'J' || x == 'L'
}

fn must_connect_right(x: char) -> bool {
    x == '-' || x == 'L' || x == 'F'
}

fn must_connect_left(x: char) -> bool {
    x == '-' || x == 'J' || x == '7'
}

fn can_connect_down(x: char) -> bool {
    return must_connect_down(x) || x == '.';
}

fn can_connect_up(x: char) -> bool {
    return must_connect_up(x) || x == '.';
}

fn can_connect_right(x: char) -> bool {
    return must_connect_right(x) || x == '.';
}

fn can_connect_left(x: char) -> bool {
    return must_connect_left(x) || x == '.';
}

fn trace_time(x: char) -> u64 {
    match x {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}
