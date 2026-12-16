use std::{
    collections::HashSet, env, fs, io::{BufRead, BufReader}
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let ops: Vec<String> = BufReader::new(f)
        .split(b' ')
        .map_while(Result::ok)
        .map(|x| String::from_utf8(x).unwrap())
        .collect();

    let times = build_set(&ops, 3);
    let sum: u32 = times.iter().sum();
    println!("{}", sum);

    let times_2 = build_set(&ops, 20);
    let sum_2: u32 = times_2.iter().sum();
    println!("{}", sum_2);
}

fn build_set(inputs: &Vec<String>, i: u32) -> HashSet<u32> {
    if i == 0 {
        let mut times: HashSet<u32> = HashSet::new();
        times.insert(0);
        return times;
    }

    let mut times = build_set(inputs, i - 1);

    let mut more_times: HashSet<u32> = HashSet::new();

    for t in &times {
        for op in inputs {
            let n = do_op(*t, op);
            if n < 10000 {
                more_times.insert(n);
            }
        }
    }

    times.extend(&more_times);

    return times;
}

fn do_op(n: u32, op: &str) -> u32 {
    let op = op.trim().strip_circumfix("[", "]").unwrap();

    if let Ok(x) = op.parse::<u32>() {
        return n * 10 + x;
    } else if op.chars().nth(0).unwrap() == '/' {
        let x = op.strip_prefix("/").unwrap().parse::<u32>().unwrap();
        return n / x;
    } else if op.chars().nth(0).unwrap() == '*' {
        let x = op.strip_prefix("*").unwrap().parse::<u32>().unwrap();
        return n * x;
    } else if op == "bksp" {
        return n / 10;
    } else if op == "oct" {
        return format!("{:o}", n).parse::<u32>().unwrap();
    } else if op.contains("->") {
        let x = op.chars().nth(0).unwrap();
        let y = op.chars().nth(3).unwrap();

        return n
            .to_string()
            .replace(x, &y.to_string())
            .parse::<u32>()
            .unwrap();
    }

    panic!();
}
