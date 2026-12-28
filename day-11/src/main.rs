use std::{
    env, fs,
    io::{BufRead, BufReader},
    range::RangeInclusive,
};

#[derive(Debug)]
enum Op {
    Add(i64),
    Sub(i64),
}

#[derive(Debug)]
enum Cond {
    GT(i64),
    LT(i64),
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let mut prog = Vec::<(Op, Option<Cond>)>::new();
    for inst in BufReader::new(f).lines().map_while(Result::ok) {
        let inst: Vec<&str> = inst.trim().split(" = ").collect();
        let inst = inst[1];

        let inst: Vec<&str> = inst.split(" if ").collect();
        let condition = inst.get(1);

        let inst = inst[0];
        let inst: Vec<&str> = inst.split(" ").collect();

        let op: Op;
        if inst[1] == "+" {
            op = Op::Add(inst[2].parse::<i64>().unwrap());
        } else if inst[1] == "-" {
            op = Op::Sub(inst[0].parse::<i64>().unwrap());
        } else {
            panic!();
        }

        let cond: Option<Cond>;
        if let Some(c) = condition {
            let c: Vec<&str> = c.split(" ").collect();
            if c[1] == ">" {
                cond = Some(Cond::GT(c[2].parse::<i64>().unwrap()));
            } else if c[1] == "<" {
                cond = Some(Cond::LT(c[2].parse::<i64>().unwrap()));
            } else {
                panic!();
            }
        } else {
            cond = None;
        }

        prog.push((op, cond));
    }

    println!("{}", run_program(&prog, 2026));

    let n = reverse_program(&prog, 2026)
        .iter()
        .map(|x| x.last - x.start + 1)
        .sum::<i64>();

    println!("{}", n);
}

fn run_program(prog: &Vec<(Op, Option<Cond>)>, init: i64) -> i64 {
    let mut acc = init;
    for (op, cond) in prog {
        match cond {
            &Some(Cond::GT(n)) => {
                if !(acc > n) {
                    continue;
                }
            }
            &Some(Cond::LT(n)) => {
                if !(acc < n) {
                    continue;
                }
            }
            _ => {}
        }

        acc = match op {
            Op::Add(n) => acc + n,
            Op::Sub(n) => n - acc,
        }
    }

    return acc;
}

fn reverse_program(prog: &Vec<(Op, Option<Cond>)>, ret: i64) -> Vec<RangeInclusive<i64>> {
    let mut acc = Vec::<RangeInclusive<i64>>::from([RangeInclusive::from(ret..=ret)]);
    for (op, cond) in prog.iter().rev() {
        // println!("{:?}", acc.len());
        // println!("{:?}", acc);
        // println!();

        let taken: Box<dyn Fn(RangeInclusive<i64>) -> Option<RangeInclusive<i64>>> = match cond {
            &Some(Cond::GT(n)) => Box::new(move |x| {
                if n < x.start {
                    Some(x)
                } else if n >= x.last {
                    None
                } else {
                    Some(RangeInclusive {
                        start: n + 1,
                        last: x.last,
                    })
                }
            }),
            &Some(Cond::LT(n)) => Box::new(move |x| {
                if n <= x.start {
                    None
                } else if n > x.last {
                    Some(x)
                } else {
                    Some(RangeInclusive {
                        start: x.start,
                        last: n - 1,
                    })
                }
            }),
            _ => Box::new(|x| Some(x)),
        };

        let not_taken: Box<dyn Fn(RangeInclusive<i64>) -> Option<RangeInclusive<i64>>> = match cond
        {
            &Some(Cond::GT(n)) => Box::new(move |x| {
                if n < x.start {
                    None
                } else if n >= x.last {
                    Some(x)
                } else {
                    Some(RangeInclusive {
                        start: x.start,
                        last: n,
                    })
                }
            }),
            &Some(Cond::LT(n)) => Box::new(move |x| {
                if n <= x.start {
                    Some(x)
                } else if n > x.last {
                    None
                } else {
                    Some(RangeInclusive {
                        start: n,
                        last: x.last,
                    })
                }
            }),
            _ => Box::new(|_| None),
        };

        let prev_acc: Vec<RangeInclusive<i64>> = match op {
            Op::Add(n) => acc
                .iter()
                .map(|x| RangeInclusive {
                    start: x.start - n,
                    last: x.last - n,
                })
                .collect(),
            Op::Sub(n) => acc
                .iter()
                .map(|x| RangeInclusive {
                    start: n - x.last,
                    last: n - x.start,
                })
                .collect(),
        };

        acc = prev_acc
            .into_iter()
            .filter_map(taken)
            .chain(acc.into_iter().filter_map(not_taken))
            .collect();

        acc = fix_compressed_vec(acc);
    }

    return acc;
}

fn fix_compressed_vec(v: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    let mut v = v;
    v.sort_by(|a, b| a.start.cmp(&b.start));

    let mut fixed = Vec::from([v[0]]);

    for r in v {
        let prev = fixed.last_mut().unwrap();
        if r.start - 1 <= prev.last {
            let new_last = r.last.max(prev.last);
            prev.last = new_last;
        } else {
            fixed.push(r)
        }
    }

    return fixed;
}
