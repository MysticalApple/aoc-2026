use std::{
    collections::HashMap,
    env, fs,
    io::{BufRead, BufReader},
};

#[derive(Clone, Debug)]
enum Info {
    Absolute((i32, i32)),
    Relative(String, (i32, i32)),
    Between(String, String),
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let f = fs::File::open(&args[1]).unwrap();

    let mut instructions: HashMap<String, Info> = HashMap::new();

    for inst in BufReader::new(f).lines().map_while(Result::ok) {
        let inst: Vec<&str> = inst.trim().split(" is ").collect();
        let object = inst[0].to_string();
        let info: Vec<&str> = inst[1].split(" ").collect();

        if info[0] == "at" {
            let coords: Vec<i32> = info[1]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            instructions.insert(object, Info::Absolute((coords[0], coords[1])));
        } else if info[0] == "between" {
            instructions.insert(
                object.clone(),
                Info::Between(info[1].to_string(), info[3].to_string()),
            );
        } else if info[1] == "from" {
            let coords: Vec<i32> = info[0]
                .split(",")
                .map(|x| x.parse::<i32>().unwrap())
                .collect();
            instructions.insert(
                object,
                Info::Relative(info[2].to_string(), (coords[0], coords[1])),
            );
        }
    }

    println!(
        "SHOVEL: {:?}",
        find_object(&mut instructions, "SHOVEL").unwrap()
    );
}

fn find_object(instructions: &mut HashMap<String, Info>, object: &str) -> Option<(i32, i32)> {
    if let Some(info) = instructions.get(object) {
        let obj_pos = match info.clone() {
            Info::Absolute(pos) => {
                return Some(pos);
            }
            Info::Relative(other_obj, offset) => {
                let other_pos = find_object(instructions, &other_obj).unwrap();
                (other_pos.0 + offset.0, other_pos.1 + offset.1)
            }
            Info::Between(obj_a, obj_b) => {
                let pos_a = find_object(instructions, &obj_a).unwrap();
                let pos_b = find_object(instructions, &obj_b).unwrap();
                ((pos_a.0 + pos_b.0) / 2, (pos_a.1 + pos_b.1) / 2)
            }
        };

        instructions.insert(object.to_string(), Info::Absolute(obj_pos));

        Some(obj_pos)
    } else {
        return None;
    }
}
