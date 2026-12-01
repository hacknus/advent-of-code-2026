use crate::io::read_file_lines;
use crate::problem::Problem;
use itertools::Itertools;

pub struct DayOne {}

impl Problem for DayOne {
    fn part_one(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let mut ids = vec![];
        for line in content {
            ids.push(line.parse::<i32>().unwrap());
        }
        let mut id_counts = ids.iter().counts();
        let sorted: Vec<(&&i32, &usize)> =
            id_counts.iter().sorted_by(|a, b| b.1.cmp(a.1)).collect();

        let product:i32 = sorted[0..3].iter().map(|(key, _)| ***key).product();

        format!("{}", product)
    }

    fn part_two(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let mut ids = vec![];
        for line in content {
            ids.push(line.parse::<i32>().unwrap());
        }
        let mut id_counts = ids.iter().counts();
        let sorted: Vec<(&&i32, &usize)> = id_counts
            .iter()
            .sorted_by(|a, b| b.1.cmp(a.1))
            .rev()
            .collect();

        let product:i32 = sorted[0..3].iter().map(|(key, _)| ***key).product();

        format!("{}", product)
    }
}

#[cfg(test)]
mod tests {}
