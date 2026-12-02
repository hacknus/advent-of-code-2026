use crate::io::read_file_lines;
use crate::problem::Problem;

pub struct DayTwo {}

#[derive(Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from(s: &str) -> Color {
        if s == "r" {
            Color::Red
        } else if s == "o" {
            Color::Orange
        } else if s == "y" {
            Color::Yellow
        } else if s == "g" {
            Color::Green
        } else if s == "b" {
            Color::Blue
        } else if s == "v" {
            Color::Violet
        } else {
            dbg!(s);
            panic!("Unknown color");
        }
    }

    fn from_highest(current: &Color, colors: &Vec<String>) -> (usize, Color) {
        match current {
            Color::Red => {
                if colors.contains(&"r".to_string()) {
                    let position = colors.iter().position(|x| x == "r").unwrap();
                    (position, Color::Red)
                } else if colors.contains(&"v".to_string()) {
                    let position = colors.iter().position(|x| x == "v").unwrap();
                    (position, Color::Violet)
                } else if colors.contains(&"b".to_string()) {
                    let position = colors.iter().position(|x| x == "b").unwrap();
                    (position, Color::Blue)
                } else if colors.contains(&"g".to_string()) {
                    let position = colors.iter().position(|x| x == "g").unwrap();
                    (position, Color::Green)
                } else if colors.contains(&"y".to_string()) {
                    let position = colors.iter().position(|x| x == "y").unwrap();
                    (position, Color::Yellow)
                } else if colors.contains(&"o".to_string()) {
                    let position = colors.iter().position(|x| x == "o").unwrap();
                    (position, Color::Orange)
                } else {
                    panic!("empty")
                }
            }
            Color::Orange => {
                if colors.contains(&"o".to_string()) {
                    let position = colors.iter().position(|x| x == "o").unwrap();
                    (position, Color::Orange)
                } else if colors.contains(&"r".to_string()) {
                    let position = colors.iter().position(|x| x == "r").unwrap();
                    (position, Color::Red)
                } else if colors.contains(&"v".to_string()) {
                    let position = colors.iter().position(|x| x == "v").unwrap();
                    (position, Color::Violet)
                } else if colors.contains(&"b".to_string()) {
                    let position = colors.iter().position(|x| x == "b").unwrap();
                    (position, Color::Blue)
                } else if colors.contains(&"g".to_string()) {
                    let position = colors.iter().position(|x| x == "g").unwrap();
                    (position, Color::Green)
                } else if colors.contains(&"y".to_string()) {
                    let position = colors.iter().position(|x| x == "y").unwrap();
                    (position, Color::Yellow)
                } else {
                    panic!("empty")
                }
            }
            Color::Yellow => {
                if colors.contains(&"y".to_string()) {
                    let position = colors.iter().position(|x| x == "y").unwrap();
                    (position, Color::Yellow)
                } else if colors.contains(&"o".to_string()) {
                    let position = colors.iter().position(|x| x == "o").unwrap();
                    (position, Color::Orange)
                } else if colors.contains(&"r".to_string()) {
                    let position = colors.iter().position(|x| x == "r").unwrap();
                    (position, Color::Red)
                } else if colors.contains(&"v".to_string()) {
                    let position = colors.iter().position(|x| x == "v").unwrap();
                    (position, Color::Violet)
                } else if colors.contains(&"b".to_string()) {
                    let position = colors.iter().position(|x| x == "b").unwrap();
                    (position, Color::Blue)
                } else if colors.contains(&"g".to_string()) {
                    let position = colors.iter().position(|x| x == "g").unwrap();
                    (position, Color::Green)
                } else {
                    panic!("empty")
                }
            }
            Color::Green => {
                if colors.contains(&"g".to_string()) {
                    let position = colors.iter().position(|x| x == "g").unwrap();
                    (position, Color::Green)
                } else if colors.contains(&"y".to_string()) {
                    let position = colors.iter().position(|x| x == "y").unwrap();
                    (position, Color::Yellow)
                } else if colors.contains(&"o".to_string()) {
                    let position = colors.iter().position(|x| x == "o").unwrap();
                    (position, Color::Orange)
                } else if colors.contains(&"r".to_string()) {
                    let position = colors.iter().position(|x| x == "r").unwrap();
                    (position, Color::Red)
                } else if colors.contains(&"v".to_string()) {
                    let position = colors.iter().position(|x| x == "v").unwrap();
                    (position, Color::Violet)
                } else if colors.contains(&"b".to_string()) {
                    let position = colors.iter().position(|x| x == "b").unwrap();
                    (position, Color::Blue)
                } else {
                    panic!("empty")
                }
            }
            Color::Blue => {
                if colors.contains(&"b".to_string()) {
                    let position = colors.iter().position(|x| x == "b").unwrap();
                    (position, Color::Blue)
                } else if colors.contains(&"g".to_string()) {
                    let position = colors.iter().position(|x| x == "g").unwrap();
                    (position, Color::Green)
                } else if colors.contains(&"y".to_string()) {
                    let position = colors.iter().position(|x| x == "y").unwrap();
                    (position, Color::Yellow)
                } else if colors.contains(&"o".to_string()) {
                    let position = colors.iter().position(|x| x == "o").unwrap();
                    (position, Color::Orange)
                } else if colors.contains(&"r".to_string()) {
                    let position = colors.iter().position(|x| x == "r").unwrap();
                    (position, Color::Red)
                } else if colors.contains(&"v".to_string()) {
                    let position = colors.iter().position(|x| x == "v").unwrap();
                    (position, Color::Violet)
                } else {
                    panic!("empty")
                }
            }
            Color::Violet => {
                if colors.contains(&"v".to_string()) {
                    let position = colors.iter().position(|x| x == "v").unwrap();
                    (position, Color::Violet)
                } else if colors.contains(&"b".to_string()) {
                    let position = colors.iter().position(|x| x == "b").unwrap();
                    (position, Color::Blue)
                } else if colors.contains(&"g".to_string()) {
                    let position = colors.iter().position(|x| x == "g").unwrap();
                    (position, Color::Green)
                } else if colors.contains(&"y".to_string()) {
                    let position = colors.iter().position(|x| x == "y").unwrap();
                    (position, Color::Yellow)
                } else if colors.contains(&"o".to_string()) {
                    let position = colors.iter().position(|x| x == "o").unwrap();
                    (position, Color::Orange)
                } else if colors.contains(&"r".to_string()) {
                    let position = colors.iter().position(|x| x == "r").unwrap();
                    (position, Color::Red)
                } else {
                    panic!("empty")
                }
            }
        }
    }
}
pub struct Instruction {
    color: Color,
}

// roygbv
impl Instruction {
    fn move_to(&self, target: &Color) -> u32 {
        match self.color {
            Color::Red => match target {
                Color::Red => 6,
                Color::Orange => 1,
                Color::Yellow => 2,
                Color::Green => 3,
                Color::Blue => 4,
                Color::Violet => 5,
            },
            Color::Orange => match target {
                Color::Red => 5,
                Color::Orange => 6,
                Color::Yellow => 1,
                Color::Green => 2,
                Color::Blue => 3,
                Color::Violet => 4,
            },
            Color::Yellow => match target {
                Color::Red => 4,
                Color::Orange => 5,
                Color::Yellow => 6,
                Color::Green => 1,
                Color::Blue => 2,
                Color::Violet => 3,
            },
            Color::Green => match target {
                Color::Red => 3,
                Color::Orange => 4,
                Color::Yellow => 5,
                Color::Green => 6,
                Color::Blue => 1,
                Color::Violet => 2,
            },
            Color::Blue => match target {
                Color::Red => 2,
                Color::Orange => 3,
                Color::Yellow => 4,
                Color::Green => 5,
                Color::Blue => 6,
                Color::Violet => 1,
            },
            Color::Violet => match target {
                Color::Red => 1,
                Color::Orange => 2,
                Color::Yellow => 3,
                Color::Green => 4,
                Color::Blue => 5,
                Color::Violet => 6,
            },
        }
    }
}

impl Problem for DayTwo {
    fn part_one(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let instructions = content.first().unwrap();
        let mut distance = 0;
        let mut instruction = Instruction { color: Color::Red };
        for instruction_char in instructions.chars() {
            let color = Color::from(&instruction_char.to_string());
            let s = instruction.move_to(&color);
            distance += s;
            instruction.color = color;
        }
        format!("{}", distance)
    }

    fn part_two(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let instructions = content.first().unwrap();
        let mut distance = 0;
        let mut instruction = Instruction { color: Color::Red };

        let mut remaining_chars: Vec<String> =
            instructions.chars().map(|s| s.to_string()).collect();

        while remaining_chars.len() > 0 {
            let (i, color) = Color::from_highest(&instruction.color, &remaining_chars);
            remaining_chars.remove(i);

            let s = instruction.move_to(&color);
            distance += s;
            instruction.color = color;
        }
        format!("{}", distance)
    }
}

#[cfg(test)]
mod tests {}
