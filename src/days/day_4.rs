use crate::io::read_file_lines;
use crate::problem::Problem;

pub struct DayFour {}

fn does_it_split(line: &str, snippet: &str) -> bool {
    let mut splits = vec![];
    let n = snippet.len();
    let mut line_to_split = line;
    while line_to_split.len() >= n {
        let (split, new_line_to_split) = line_to_split.split_at(n);
        line_to_split = new_line_to_split;
        splits.push(split.to_string());
    }
    // add the trailing end
    if line_to_split.len() > 0 {
        splits.push(line_to_split.to_string());
    }

    // we can skip the first one
    // splits = splits.into_iter().skip(1).collect::<Vec<String>>();

    let mut snippet = snippet.chars().collect::<Vec<char>>();

    // compare with the question marks
    for split in splits {
        for (c, c_snippet) in split.chars().zip(snippet.iter_mut()) {
            if c == *c_snippet || c == '?' {
                // NO OP
            } else if *c_snippet == '?' {
                // replace the placeholder
                *c_snippet = c;
            } else {
                return false;
            }
        }
    }
    true
}

fn check_line(line: &str) -> usize {
    let mut result = line.len();
    for i in 1..line.chars().count() {
        let instruction = line
            .chars()
            .take(i)
            .map(|s| s.to_string())
            .collect::<String>();
        if does_it_split(&line, &instruction) {
            result = i;
            break;
        }
    }
    result
}

impl Problem for DayFour {
    fn part_one(&self, input: &str) -> String {
        let contents = read_file_lines(input);

        let mut sum = 0;

        for line in contents {
            let number = check_line(&line);

            sum += number;
        }

        format!("{}", sum)
    }

    fn part_two(&self, input: &str) -> String {
        let contents = read_file_lines(input);

        let line = contents.into_iter().collect::<String>();
        let number = check_line(&line);

        format!("{}", number)
    }
}

#[cfg(test)]
mod tests {}
