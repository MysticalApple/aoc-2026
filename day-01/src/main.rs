use std::{
    collections::HashMap,
    env, fs,
    io::{BufRead, BufReader},
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let mut m: HashMap<String, u32> = HashMap::new();

    for val in BufReader::new(f).lines().map_while(Result::ok) {
        *m.entry(val).or_default() += 1;
    }

    let mut vals: Vec<(String, u32)> = m.into_iter().collect();
    vals.sort_by(|a, b| b.1.cmp(&a.1));

    println!(
        "{}",
        vals[..3]
            .iter()
            .fold(1, |f, (id, _)| { f * id.parse::<u32>().unwrap() })
    );
    println!(
        "{}",
        vals[vals.len()-3..]
            .iter()
            .fold(1, |f, (id, _)| { f * id.parse::<u32>().unwrap() })
    );
}
