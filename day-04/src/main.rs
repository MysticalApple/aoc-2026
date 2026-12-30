use std::{
    env, fs,
    io::{BufRead, BufReader},
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let lines = BufReader::new(f)
        .lines()
        .map_while(Result::ok)
        .collect::<Vec<String>>();

    let mut sum: usize = 0;
    for code in lines.iter() {
        for i in 1..=code.len() {
            if is_solvable(code.as_str(), i) {
                sum += i;
                break;
            }
        }
    }

    println!("{}", sum);

    let code = lines.join("");
    for i in 1..=code.len() {
        if is_solvable(code.as_str(), i) {
            println!("{}", i);
            break;
        }
    }
}

fn is_solvable(code: &str, n: usize) -> bool {
    let mut v: Vec<Vec<char>> = vec![Vec::new(); n];

    for (i, c) in code.chars().enumerate() {
        if c != '?' {
            v[i % n].push(c);
        }
    }

    return v.iter().all(|x| x.iter().all(|c| *c == x[0]));
}
