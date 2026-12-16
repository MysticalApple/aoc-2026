use std::{collections::HashMap, env, fs, io::Read};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut f = fs::File::open(&args[1]).unwrap();

    let mut dists: HashMap<(char, char), usize> = HashMap::new();
    for s in "roygbv".chars() {
        for d in "roygbv".chars() {
            let a = "roygbvroygbv".find(s).unwrap();
            let b = "roygbvroygbv"[a + 1..].find(d).unwrap();

            dists.insert((s, d), b + 1);
        }
    }

    let mut prog: String = "r".to_string();
    f.read_to_string(&mut prog).unwrap();
    prog = prog.trim().to_string();

    let dist: usize = prog
        .chars()
        .zip(prog[1..].chars())
        .map(|x| {
            dists.get(&x).unwrap()
        })
        .sum();

    println!("{}", dist);

    let prog2 = {
        let mut bytes = prog.into_bytes();
        bytes.sort_by_key(|&c| "rvbgyo".find(c as char).unwrap());
        String::from_utf8(bytes).unwrap()
    };

    let dist2: usize = prog2
        .chars()
        .zip(prog2[1..].chars())
        .map(|x| {
            dists.get(&x).unwrap()
        })
        .sum();

    println!("{}", dist2);
}
