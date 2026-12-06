use crate::io::read_file_lines;
use crate::problem::Problem;
use itertools::Itertools;
use regex::Regex;
use std::collections::HashSet;

pub struct DayFive {}

#[derive(Debug, Eq, Hash, PartialEq)]
pub enum Instruction {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace((i32, i32)),
    Octal,
    Backspace,
}

impl Instruction {
    pub fn from(text: &str) -> Instruction {
        // multiply
        let re = Regex::new(r"\[\*(\d*?)\]").unwrap();
        for cap in re.captures_iter(text) {
            return Instruction::Multiply(cap[1].parse::<i32>().unwrap());
        }
        // divide
        let re = Regex::new(r"\[\/(\d*?)\]").unwrap();
        for cap in re.captures_iter(text) {
            return Instruction::Divide(cap[1].parse::<i32>().unwrap());
        }
        // replace
        let re = Regex::new(r"\[(\d*?)->(\d)\]").unwrap();
        for cap in re.captures_iter(text) {
            return Instruction::Replace((
                cap[1].parse::<i32>().unwrap(),
                cap[2].parse::<i32>().unwrap(),
            ));
        }
        // append
        let re = Regex::new(r"\[(\d*?)\]").unwrap();
        for cap in re.captures_iter(text) {
            return Instruction::Append(cap[1].parse::<i32>().unwrap());
        }

        // oct
        if text == "[oct]" {
            return Instruction::Octal;
        }

        // backsp
        if text == "[bksp]" {
            return Instruction::Backspace;
        }

        panic!("Unknown instruction: {}", text);
    }
}

fn handle_instruction(value: i32, instruction: &Instruction) -> i32 {
    match instruction {
        Instruction::Append(x) => value * 10 + x,
        Instruction::Multiply(x) => value * x,
        Instruction::Divide(x) => value / x,
        Instruction::Replace((x, y)) => {
            let value_str = value.to_string();
            let new_str = value_str.replace(&x.to_string(), &y.to_string());
            new_str.parse::<i32>().unwrap()
        }
        Instruction::Octal => format!("{value:o}").parse::<i32>().unwrap(),
        Instruction::Backspace => value / 10,
    }
}

fn handle_instruction_four_digit_max(value: i32, instruction: &Instruction) -> i32 {
    let result = handle_instruction(value, instruction);
    if result.to_string().len() > 4 {
        value
    } else {
        result
    }
}

impl Problem for DayFive {
    fn part_one(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let line = content.get(0).unwrap();
        let instructions_str = line.split(" ").collect::<Vec<&str>>();
        let mut instructions = vec![];
        for instr_str in instructions_str {
            instructions.push(Instruction::from(instr_str));
        }

        let mut results = HashSet::new();

        let mut calculations = vec![];

        for perm in (0..3)
            .map(|_| instructions.iter())
            .multi_cartesian_product()
        {
            calculations.push(perm);
        }

        for calc in calculations {
            let mut value = 0;
            for op in calc.iter() {
                value = handle_instruction(value, op);
            }
            results.insert(value);
        }

        dbg!(&results);

        format!("{}", results.iter().sum::<i32>())
    }

    fn part_two(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let line = content.get(0).unwrap();
        let instructions_str = line.split(" ").collect::<Vec<&str>>();
        let mut instructions = vec![];
        for instr_str in instructions_str {
            instructions.push(Instruction::from(instr_str));
        }

        let mut results = HashSet::new();

        let mut calculations = vec![];

        for perm in (0..3)
            .map(|_| instructions.iter())
            .multi_cartesian_product()
        {
            calculations.push(perm);
        }

        for calc in calculations {
            let mut value = 0;
            for op in calc.iter() {
                value = handle_instruction_four_digit_max(value, op);
            }
            results.insert(value);
        }

        dbg!(&results);

        format!("{}", results.iter().sum::<i32>())
    }
}

#[cfg(test)]
mod tests {}
