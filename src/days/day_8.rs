use crate::io::read_file_lines;
use crate::problem::Problem;
use std::io::BufRead;

pub struct DayEight {}

impl Problem for DayEight {
    fn part_one(&self, input: &str) -> String {
        let contents = read_file_lines(input);
        let mut password_start = 0;
        let mut password_length = 0;
        let mut seed = "".to_string();
        for line in contents.iter() {
            let splits: Vec<&str> = line.split(": ").collect();
            if splits[0] == "Seed" {
                seed = splits[1].to_string();
            } else if splits[0] == "Password start" {
                password_start = splits[1].parse::<usize>().unwrap();
            } else if splits[0] == "Password length" {
                password_length = splits[1].parse::<usize>().unwrap();
            }
        }

        let mut password = seed;

        for i in 0..(password_length + password_start) {
            // take the nth chars:
            let take = password.chars().skip(i).take(i + 1).collect::<String>();
            password.extend(take.chars().rev());
        }

        format!(
            "{}",
            password
                .chars()
                .skip(password_start - 1)
                .take(password_length)
                .collect::<String>()
        )
    }

    fn part_two(&self, input: &str) -> String {
        let contents = read_file_lines(input);
        let mut password_start = 0;
        let mut password_length = 0;
        let mut seed = "".to_string();
        for line in contents.iter() {
            let splits: Vec<&str> = line.split(": ").collect();
            if splits[0] == "Seed" {
                seed = splits[1].to_string();
            } else if splits[0] == "Password start" {
                password_start = splits[1].parse::<usize>().unwrap();
            } else if splits[0] == "Password length" {
                password_length = splits[1].parse::<usize>().unwrap();
            }
        }
        password_start += 100000000000000;

        let mut password = seed;

        for i in 0..(password_length + password_start) {
            // take the nth chars:
            let take = password.chars().skip(i).take(i + 1).collect::<String>();
            password.extend(take.chars().rev());
        }

        format!(
            "{}",
            password
                .chars()
                .skip(password_start - 1)
                .take(password_length)
                .collect::<String>()
        )
    }
}

#[cfg(test)]
mod tests {}
