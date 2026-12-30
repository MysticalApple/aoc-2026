use std::{
    collections::HashMap,
    env, fs,
    io::{BufRead, BufReader},
    ops::{Add, Div, Mul, Sub},
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use ndarray::Array2;

#[derive(Clone, Debug, Copy)]
struct Point(f64, f64);

impl PartialEq for Point {
    fn eq(&self, rh: &Self) -> bool {
        let cmp = *self - *rh;
        f64::abs(cmp.0) < 0.01 && f64::abs(cmp.1) < 0.01
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, rh: Self) -> Self {
        Point(self.0 + rh.0, self.1 + rh.1)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rh: Self) -> Self {
        Point(self.0 - rh.0, self.1 - rh.1)
    }
}

impl Mul for Point {
    type Output = Self;

    fn mul(self, rh: Self) -> Self {
        Point(self.0 * rh.0, self.1 * rh.1)
    }
}

impl Div for Point {
    type Output = Self;

    fn div(self, rh: Self) -> Self {
        Point(self.0 / rh.0, self.1 / rh.1)
    }
}

#[derive(Clone, Debug)]
enum Info {
    Absolute(Point),
    Relative(usize, Point),
    Between(usize, usize),
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    /* Parse instructions */
    let mut instructions: Vec<(usize, Info)> = Vec::new();
    for inst in BufReader::new(f).lines().map_while(Result::ok) {
        let inst: Vec<&str> = inst.trim().split(" is ").collect();
        let obj_id = get_id(inst[0]);

        let info: Vec<&str> = inst[1].split(" ").collect();

        if info[0] == "at" {
            let coords: Vec<f64> = info[1]
                .split(",")
                .map(|x| x.parse::<f64>().unwrap())
                .collect();

            instructions.push((obj_id, Info::Absolute(Point(coords[0], coords[1]))));
        } else if info[0] == "between" {
            instructions.push((obj_id, Info::Between(get_id(info[1]), get_id(info[3]))));
        } else if info[1] == "from" {
            let coords: Vec<f64> = info[0]
                .split(",")
                .map(|x| x.parse::<f64>().unwrap())
                .collect();

            instructions.push((
                obj_id,
                Info::Relative(get_id(info[2]), Point(coords[0], coords[1])),
            ));
        }
    }

    // println!("{:?}", ID_MAP);

    /* Generate matrix */
    let mut mat = Array2::from_elem(
        (instructions.len(), NEXT_ID.load(Ordering::Relaxed) + 1),
        Point(0., 0.),
    );

    for (i, (obj_id, info)) in instructions.iter().enumerate() {
        let mut row = mat.row_mut(i);
        match info {
            Info::Absolute(pos) => {
                row[*obj_id] = Point(1., 1.);
                *row.last_mut().unwrap() = *pos;
            }
            Info::Relative(other_obj, offset) => {
                row[*obj_id] = Point(1., 1.);
                row[*other_obj] = Point(-1., -1.);
                *row.last_mut().unwrap() = *offset;
            }
            Info::Between(obj_a, obj_b) => {
                row[*obj_id] = Point(1., 1.);
                row[*obj_a] = Point(-0.5, -0.5);
                row[*obj_b] = Point(-0.5, -0.5);
            }
        }
    }

    // println!("{:?}", mat);

    /* Gaussian elimination to get row echelon. Algorithm taken from
     * https://en.wikipedia.org/wiki/Gaussian_elimination#Pseudocode */
    let mut h = 0;
    let mut k = 0;

    while h < mat.nrows() && k < mat.ncols() {
        /* Try to find a pivot: */
        let i_max = mat
            .column(k)
            .iter()
            .enumerate()
            .filter(|(i, _)| *i >= h)
            .max_by(|(_, a), (_, b)| a.0.abs().total_cmp(&b.0.abs()))
            .map(|(i, _)| i)
            .unwrap();

        if mat[(i_max, k)] == Point(0.0, 0.0) {
            /* No pivot in this column, pass to next column */
            k += 1;
            continue;
        }

        /* Swap with pivot row */
        for i in 0..mat.ncols() {
            mat.swap((h, i), (i_max, i));
        }

        /* Do for all rows below pivot: */
        for i in h + 1..mat.nrows() {
            let f = mat[(i, k)] / mat[(h, k)];

            /* Optimization: fill the lower part of pivot column with zeroes: */
            mat[(i, k)] = Point(0., 0.);
            /* Do for all remaining elements in current row: */
            for j in k + 1..mat.ncols() {
                mat[(i, j)] = mat[(i, j)] - mat[(h, j)] * f;
            }
        }

        /* Increase pivot row and column */
        h += 1;
        k += 1;
    }

    // println!("{:?}", mat);
    for i in 0..mat.nrows() {
        for j in 0..i {
            if mat[(i, j)] != Point(0., 0.) {
                println!("BAD VALUE: {:?} at ({}, {})", mat[(i, j)], i, j);
            }
        }
    }

    /* Back substitution to get rref and solve system */
    h = mat.nrows() - 1;
    while h > 0 {
        /* find leading index */
        match mat
            .row(h)
            .iter()
            .enumerate()
            .filter(|(i, p)| **p != Point(0., 0.) && *i != mat.ncols() - 1)
            .map(|(i, _)| i)
            .next()
        {
            Some(x) => k = x,
            None => {
                /* row h is all 0s */
                h -= 1;
                continue;
            }
        }

        if mat[(h, k)] != Point(1., 1.) {
            let f = mat[(h, k)];
            for i in k..mat.ncols() {
                mat[(h, i)] = mat[(h, i)] / f;
            }
        }

        for i in 0..h {
            let f = mat[(i, k)];
            if f == Point(0., 0.) {
                continue;
            }

            /* rowi -= rowh * f */
            for j in k..mat.ncols() {
                mat[(i, j)] = mat[(i, j)] - mat[(h, j)] * f;
            }
        }

        h -= 1;
    }

    // println!("{:?}", mat);

    match mat
        .rows()
        .into_iter()
        .filter(|r| r[get_id("SHOVEL")] == Point(1., 1.))
        .next()
    {
        Some(r) => println!("{},{}", r.last().unwrap().0 as isize, r.last().unwrap().1 as isize),
        None => println!("Could not find shovel."),
    }

    match mat
        .rows()
        .into_iter()
        .filter(|r| r[get_id("X")] == Point(1., 1.))
        .next()
    {
        Some(r) => println!("{},{}", r.last().unwrap().0 as isize, r.last().unwrap().1 as isize),
        None => println!("Could not find X."),
    }
}

static ID_MAP: LazyLock<Mutex<HashMap<String, usize>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
fn get_id(object: &str) -> usize {
    let mut map = ID_MAP.lock().unwrap();

    return *map
        .entry(object.to_string())
        .or_insert_with(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
}
