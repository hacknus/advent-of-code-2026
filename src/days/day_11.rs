use crate::io::read_file_lines;
use crate::problem::Problem;
use std::io::BufRead;

pub struct DayEleven {}

impl Problem for DayEleven {
    fn part_one(&self, input: &str) -> String {
        let contents = read_file_lines(input);

        let mut acc = 2026;
        for line in contents {
            dbg!(acc);
            if line.contains("if") {
                if line.contains("<")
                    && let Some(splits_larger) = line.split("acc < ").last()
                {
                    if acc >= splits_larger.parse::<i64>().unwrap() {
                        continue;
                    }
                }
                if line.contains(">")
                    && let Some(splits_smaller) = line.split("acc > ").last()
                {
                    if acc <= splits_smaller.parse::<i64>().unwrap() {
                        continue;
                    }
                }
            }
            if line.contains("acc = acc +") {
                if let Some(acc_add) = line.split("acc + ").last() {
                    acc += acc_add.split(" if").next().unwrap().parse::<i64>().unwrap();
                }
            } else if line.contains("- acc") {
                if let Some(acc_sub) = line.split("acc = ").last() {
                    acc = acc_sub
                        .split(" - acc")
                        .next()
                        .unwrap()
                        .parse::<i64>()
                        .unwrap()
                        - acc;
                }
            } else {
                panic!("Invalid line: {}", line);
            }
        }

        format!("{}", acc)
    }

    fn part_two(&self, input: &str) -> String {
        let contents = read_file_lines(input);

        format!("{}", "")
    }
}

#[cfg(test)]
mod tests {}
