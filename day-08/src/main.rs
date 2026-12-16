use std::{
    env, fs,
    io::{BufRead, BufReader},
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let lines: Vec<String> = BufReader::new(f).lines().map_while(Result::ok).collect();

    let seed = lines[0].split(" ").last().unwrap();
    let start = lines[1]
        .split(" ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = lines[2]
        .split(" ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let password1: String = (start - 1..start - 1 + length)
        .map(|i| at_index(seed, i))
        .collect();
    println!("Password 1: {}", password1);

    let password2: String = (100000000000000 + start - 1..100000000000000 + start - 1 + length)
        .map(|i| at_index(seed, i))
        .collect();
    println!("Password 2: {}", password2);
}

/* Find nearest T_n <= i - l
 * pass[i] = pass[T_n + 2n + l - i] */
fn at_index(seed: &str, i: usize) -> char {
    // println!("at_index({})", i);
    if i < seed.len() {
        return seed.as_bytes()[i] as char;
    }

    let n = closest_triangle(i - seed.len());
    let t = triangle(n);

    // println!("T_{n} = {t}");

    let new_i = t + 2 * n + seed.len() - i;

    return at_index(seed, new_i);
}

/* https://math.stackexchange.com/questions/1417579/largest-triangular-number-less-than-a-given-natural-number */
fn closest_triangle(n: usize) -> usize {
    ((1. + (1. + 8. * (n as f64)).sqrt()) / 2.).floor() as usize - 1
}

fn triangle(n: usize) -> usize {
    (n | 1) * ((n + 1) / 2)
}
