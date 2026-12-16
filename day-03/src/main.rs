use std::{
    env, fs,
    io::{BufRead, BufReader},
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let map: Vec<Vec<char>> = BufReader::new(f)
        .lines()
        .map_while(Result::ok)
        .map(|x| x.chars().collect())
        .collect();

    let sum: u32 = (1..map.len()).map(|x| count_squares(&map, x, false)).sum();
    println!("{}", sum);

    let sum_2: u32 = (1..map.len()).map(|x| count_squares(&map, x, true)).sum();
    println!("{}", sum_2);
}

fn count_squares(map: &Vec<Vec<char>>, size: usize, rot: bool) -> u32 {
    let mut sum = 0;
    for skew in 0..(if rot { size } else { 1 }) {
        for i in 0..(map.len() - size) {
            for j in skew..(map.len() - size + skew) {
                let mut r: usize = i;
                let mut c: usize = j;

                if map[r][c] != '#' {
                    continue;
                }

                r += skew;
                c += size - skew;

                if map[r][c] != '#' {
                    continue;
                }

                r += size - skew;
                c -= skew;

                if map[r][c] != '#' {
                    continue;
                }

                r -= skew;
                c -= size - skew;

                if map[r][c] != '#' {
                    continue;
                }

                sum += 1;
            }
        }
    }

    return sum;
}
