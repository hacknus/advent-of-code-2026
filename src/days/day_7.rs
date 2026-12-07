use crate::io::read_file_lines;
use crate::problem::Problem;
use std::collections::HashMap;

pub struct DaySeven {}

#[derive(Debug)]
enum Operation {
    IsAt((i32, i32)),
    IsFrom(String, (i32, i32)),
    IsBetween(String, String),
}

impl Operation {
    fn from(input: &Vec<&str>) -> Operation {
        if input.contains(&"at") {
            let position = input.last().unwrap();
            let pos_split = position
                .split(",")
                .map(|s| s.parse::<i32>().unwrap())
                .collect::<Vec<i32>>();
            Operation::IsAt((pos_split[0], pos_split[1]))
        } else if input.contains(&"from") {
            let reference = input.last().unwrap().to_string();
            let position = input[1];
            let pos_split = position
                .split(",")
                .map(|s| s.parse::<i32>().unwrap())
                .collect::<Vec<i32>>();
            Operation::IsFrom(reference, (pos_split[0], pos_split[1]))
        } else if input.contains(&"between") {
            let ref_a = input[2].to_string();
            let ref_b = input[4].to_string();
            Operation::IsBetween(ref_a, ref_b)
        } else {
            panic!("Invalid operation")
        }
    }
}

fn walk(target: &str, locations: &HashMap<String, Operation>) -> (i32, i32) {
    dbg!(&target);
    //    dbg!(locations.get(target));
    let target_operation = locations.get(target).unwrap();
    match target_operation {
        Operation::IsAt((location)) => (location.0, location.1),
        Operation::IsFrom(reference, delta) => {
            let reference = walk(reference, locations);
            (reference.0 + delta.0, reference.1 + delta.1)
        }
        Operation::IsBetween(ref_a, ref_b) => {
            let ref_b = walk(ref_b, locations);
            let ref_a = walk(ref_a, locations);
            ((ref_a.0 + ref_b.0) / 2, (ref_a.1 + ref_b.1) / 2)
        }
    }
}

impl Problem for DaySeven {
    fn part_one(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let mut locations = HashMap::new();
        for line in content {
            let line_split = line.split(" ").collect::<Vec<&str>>();
            let location = line_split.first().unwrap().to_string();
            let remaining_line_split = line_split.into_iter().skip(1).collect::<Vec<&str>>();
            let op = Operation::from(&remaining_line_split);
            locations.insert(location, op);
        }

        let target = "SHOVEL";
        let target_position = walk(target, &locations);
        let target_position_str = format!("{:?}", target_position);
        let target_position_str = target_position_str
            .strip_suffix(")")
            .unwrap()
            .strip_prefix("(")
            .unwrap()
            .replace(" ", "");

        format!("{}", target_position_str)
    }

    fn part_two(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let mut locations = HashMap::new();
        for line in content {
            let line_split = line.split(" ").collect::<Vec<&str>>();
            let location = line_split.first().unwrap().to_string();
            let remaining_line_split = line_split.into_iter().skip(1).collect::<Vec<&str>>();
            let op = Operation::from(&remaining_line_split);
            locations.insert(location, op);
        }

        let target = "X";
        let target_position = walk(target, &locations);
        let target_position_str = format!("{:?}", target_position);
        let target_position_str = target_position_str
            .strip_suffix(")")
            .unwrap()
            .strip_prefix("(")
            .unwrap()
            .replace(" ", "");

        format!("{}", target_position_str)
    }
}

#[cfg(test)]
mod tests {}
