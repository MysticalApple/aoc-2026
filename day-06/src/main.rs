use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
    io::{BufRead, BufReader},
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let mut conns: HashMap<u32, HashSet<u32>> = HashMap::new();

    for conn in BufReader::new(f).lines().map_while(Result::ok) {
        let conn: Vec<&str> = conn.split("-").collect();
        let u = conn[0].parse::<u32>().unwrap();
        let v: Vec<u32> = conn[1]
            .split(",")
            .map(|x| x.parse::<u32>().unwrap())
            .collect();

        for &x in &v {
            conns.entry(x).or_default().insert(u);
        }

        conns.entry(u).or_default().extend(v);
    }

    let n = conns.len().isqrt();

    let corners: Vec<u32> = conns
        .iter()
        .filter_map(|x| if x.1.len() != 2 { None } else { Some(*x.0) })
        .collect();

    let mut light: u32 = corners[0];
    let mut visited: Vec<u32> = vec![light];
    for _ in 0..n / 2 {
        let to_visit: Vec<u32> = conns
            .get(&light)
            .unwrap()
            .iter()
            .filter_map(|x| if visited.contains(x) { None } else { Some(*x) })
            .collect();

        visited.push(to_visit[0]);
        visited.push(to_visit[1]);

        let u: &HashSet<u32> = conns.get(&to_visit[0]).unwrap();
        let v: &HashSet<u32> = conns.get(&to_visit[1]).unwrap();

        let next: Vec<u32> = u
            .intersection(v)
            .filter_map(|x| if light == *x { None } else { Some(*x) })
            .collect();

        if next.len() > 1 {
            panic!();
        }

        light = next[0];
    }

    println!("{}", light);

    let known: HashMap<u32, (usize, usize)> =
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);

    let mut candidates: HashMap<(usize, usize), u32> = HashMap::new();
    for c in corners {
        let pos = trilaterate(&conns, &known, c);
        for p in pos {
            candidates.insert(p, c);
        }
    }

    let mut corners: HashMap<u32, (usize, usize)> = HashMap::new();
    let pos: HashSet<&(usize, usize)> = candidates.keys().collect();

    for &&p0 in &pos {
        let p1 = (p0.0 + n - 1, p0.1);
        let p2 = (p0.0, p0.1 + n - 1);
        let p3 = (p0.0 + n - 1, p0.1 + n - 1);
        if pos.contains(&p1) && pos.contains(&p2) && pos.contains(&p3) {
            corners = HashMap::from([
                (*candidates.get(&p0).unwrap(), p0),
                (*candidates.get(&p1).unwrap(), p1),
                (*candidates.get(&p2).unwrap(), p2),
                (*candidates.get(&p3).unwrap(), p3),
            ]);
            break;
        }
    }

    let pos = trilaterate(&conns, &corners, 2026).into_iter().next().unwrap();

    println!("{},{}", pos.0, pos.1);
}

fn trilaterate(
    conns: &HashMap<u32, HashSet<u32>>,
    known: &HashMap<u32, (usize, usize)>,
    p: u32,
) -> HashSet<(usize, usize)> {
    let mut dists: Vec<(u32, usize, usize)> = known
        .iter()
        .map(|x| (*x.0, get_distance(&conns, p, *x.0), 0))
        .collect();

    let mut candidates: HashSet<(usize, usize)> = HashSet::new();

    for i in 0..100usize {
        for j in 0..100usize {
            for d in &mut dists {
                d.2 =
                    known.get(&d.0).unwrap().0.abs_diff(i) + known.get(&d.0).unwrap().1.abs_diff(j);
            }

            if dists.iter().all(|x| x.1 == x.2) {
                candidates.insert((i, j));
            }
        }
    }

    return candidates;
}

fn get_distance(conns: &HashMap<u32, HashSet<u32>>, src: u32, dst: u32) -> usize {
    let mut q = VecDeque::<u32>::new();
    let mut visited = HashSet::<u32>::new();
    let mut distance = HashMap::<u32, usize>::new();

    visited.insert(src);
    distance.entry(src).insert_entry(0);
    q.push_front(src);

    while !q.is_empty() {
        let s = q.pop_front().unwrap();

        if s == dst {
            return *(distance.get(&s).unwrap());
        }

        for u in conns.get(&s).unwrap() {
            if visited.contains(u) {
                continue;
            }

            visited.insert(*u);
            *(distance.entry(*u).or_default()) = distance.get(&s).unwrap() + 1;
            q.push_back(*u);
        }
    }

    return 0;
}
