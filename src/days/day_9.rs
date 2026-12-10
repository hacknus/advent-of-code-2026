use crate::io::read_file_lines;
use crate::problem::Problem;

pub struct DayNine {}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Field {
    Damaged = 0, // .
    Obstruction, // #
    Vertical,    // |
    Horizontal,  // -
    BelowRight,  // F
    BelowLeft,   // 7
    AboveRight,  // L
    AboveLeft,   // J
}

impl Field {
    fn from(input: &str) -> Field {
        if input == "." {
            Field::Damaged
        } else if input == "#" {
            Field::Obstruction
        } else if input == "|" {
            Field::Vertical
        } else if input == "-" {
            Field::Horizontal
        } else if input == "F" {
            Field::BelowRight
        } else if input == "7" {
            Field::BelowLeft
        } else if input == "L" {
            Field::AboveRight
        } else if input == "J" {
            Field::AboveLeft
        } else {
            panic!("Unknown field {}", input);
        }
    }

    fn print_time(self, x: usize, y: usize) -> usize {
        (1 + y + x * 1000)
            * match self {
                Field::Damaged => 0,
                Field::Obstruction => 0,
                Field::Vertical => 2,
                Field::Horizontal => 3,
                Field::BelowRight => 5,
                Field::BelowLeft => 7,
                Field::AboveRight => 11,
                Field::AboveLeft => 13,
            }
    }

    fn as_str(self) -> &'static str {
        match self {
            Field::Damaged => ".",
            Field::Obstruction => "#",
            Field::Vertical => "|",
            Field::Horizontal => "-",
            Field::BelowRight => "F",
            Field::BelowLeft => "7",
            Field::AboveRight => "L",
            Field::AboveLeft => "J",
        }
    }
}

const ALL_POSSIBILITIES: [Field; 6] = [
    Field::Vertical,
    Field::Horizontal,
    Field::AboveLeft,
    Field::AboveRight,
    Field::BelowLeft,
    Field::BelowRight,
];

fn remove_possibilities(
    x: isize,
    y: isize,
    possibilities: &mut Vec<Vec<Vec<Field>>>,
    excludes: &Vec<Field>,
) {
    let height = possibilities.len() as isize;
    let width = possibilities[0].len() as isize;

    if y < height && y >= 0 && x < width && x >= 0 {
        possibilities[y as usize][x as usize].retain(|field| !excludes.contains(field));
        // for p in excludes.iter() {
        //     if let Some(index) = possibilities[y as usize][x as usize]
        //         .iter()
        //         .position(|px| *px == *p)
        //     {
        //         possibilities[y as usize][x as usize].remove(index);
        //     }
        // }
    }
}

fn render(map: &Vec<Vec<Field>>) {
    for line in map {
        for field in line {
            print!("{}", field.as_str());
        }
        println!();
    }
}
impl Problem for DayNine {
    fn part_one(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let width = content[0].len() as isize;
        let height = content.len() as isize;

        let mut map = Vec::new();
        for line in content {
            map.push(
                line.chars()
                    .map(|c| Field::from(&c.to_string()))
                    .collect::<Vec<Field>>(),
            );
        }

        // do all corners
        //TODO only if they are empty!
        map[0][0] = Field::BelowRight;
        map[height as usize - 1][width as usize - 1] = Field::AboveLeft;
        map[height as usize - 1][0] = Field::AboveRight;
        map[0][width as usize - 1] = Field::BelowLeft;

        let mut possibilities = vec![vec![vec![]; width as usize]; height as usize];
        for x in 0..width {
            for y in 0..height {
                if map[y as usize][x as usize] == Field::Damaged {
                    for poss in ALL_POSSIBILITIES {
                        possibilities[y as usize][x as usize].push(poss);
                    }
                }
            }
        }

        let mut old_map = vec![vec![Field::Damaged; width as usize]; height as usize];

        while old_map != map {
            old_map = map.clone();

            for x in 0..width {
                for y in 0..height {
                    // left border
                    if x == 0 && y != 0 && y != height - 1 {
                        let allowed = [Field::BelowRight, Field::AboveRight, Field::Vertical];
                        let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                        not_allowed.retain(|&p| !allowed.contains(&p));
                        remove_possibilities(x, y, &mut possibilities, &not_allowed);
                    }
                    // right border
                    if x == width - 1 && y != 0 && y != height - 1 {
                        let allowed = [Field::BelowLeft, Field::AboveLeft, Field::Vertical];
                        let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                        not_allowed.retain(|&p| !allowed.contains(&p));
                        remove_possibilities(x, y, &mut possibilities, &not_allowed);
                    }
                    // bottom border
                    if y == height - 1 && x != 0 && x != width - 1 {
                        let allowed = [Field::AboveLeft, Field::AboveRight, Field::Horizontal];
                        let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                        not_allowed.retain(|&p| !allowed.contains(&p));
                        remove_possibilities(x, y, &mut possibilities, &not_allowed);
                    }
                    // top border
                    if y == 0 && x != 0 && x != width - 1 {
                        let allowed = [Field::BelowLeft, Field::BelowRight, Field::Horizontal];
                        let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                        not_allowed.retain(|&p| !allowed.contains(&p));
                        remove_possibilities(x, y, &mut possibilities, &not_allowed);
                    }
                    match map[y as usize][x as usize] {
                        Field::Damaged => {
                            // pass;
                        }
                        Field::Obstruction => {
                            // left of it can be
                            let allowed = [Field::BelowLeft, Field::AboveLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x - 1, y, &mut possibilities, &not_allowed);

                            // right of it can be
                            let allowed = [Field::BelowRight, Field::AboveRight, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x + 1, y, &mut possibilities, &not_allowed);

                            // above can be
                            let allowed = [Field::AboveRight, Field::AboveLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y - 1, &mut possibilities, &not_allowed);

                            // below can be
                            let allowed = [Field::BelowRight, Field::BelowLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y + 1, &mut possibilities, &not_allowed);
                        }
                        Field::Vertical => {
                            // above can be
                            let allowed = [Field::BelowRight, Field::BelowLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y - 1, &mut possibilities, &not_allowed);

                            // below can be
                            let allowed = [Field::AboveRight, Field::AboveLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y + 1, &mut possibilities, &not_allowed);

                            // right can be
                            let allowed = [Field::AboveRight, Field::BelowRight, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x + 1, y, &mut possibilities, &not_allowed);

                            // left can be
                            let allowed = [Field::BelowLeft, Field::AboveLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x - 1, y, &mut possibilities, &not_allowed);
                        }
                        Field::Horizontal => {
                            // above can be
                            let allowed = [Field::AboveRight, Field::AboveLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y - 1, &mut possibilities, &not_allowed);

                            // below can be
                            let allowed = [Field::BelowRight, Field::BelowLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y + 1, &mut possibilities, &not_allowed);

                            // right can be
                            let allowed = [Field::BelowLeft, Field::AboveLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x + 1, y, &mut possibilities, &not_allowed);

                            // left can be
                            let allowed = [Field::BelowRight, Field::AboveRight, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x - 1, y, &mut possibilities, &not_allowed);
                        }
                        Field::BelowRight => {
                            // above can be
                            let allowed = [Field::AboveRight, Field::AboveLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y - 1, &mut possibilities, &not_allowed);

                            // below can be
                            let allowed = [Field::AboveRight, Field::AboveLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y + 1, &mut possibilities, &not_allowed);

                            // right can be
                            let allowed = [Field::BelowLeft, Field::AboveLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x + 1, y, &mut possibilities, &not_allowed);

                            // left can be
                            let allowed = [Field::BelowLeft, Field::AboveLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x - 1, y, &mut possibilities, &not_allowed);
                        }
                        Field::BelowLeft => {
                            // above can be
                            let allowed = [Field::AboveRight, Field::AboveLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y - 1, &mut possibilities, &not_allowed);

                            // below can be
                            let allowed = [Field::AboveRight, Field::AboveLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y + 1, &mut possibilities, &not_allowed);

                            // right can be
                            let allowed = [Field::AboveRight, Field::BelowRight, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x + 1, y, &mut possibilities, &not_allowed);

                            // left can be
                            let allowed = [Field::AboveRight, Field::BelowRight, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x - 1, y, &mut possibilities, &not_allowed);
                        }
                        Field::AboveRight => {
                            // above can be
                            let allowed = [Field::BelowRight, Field::BelowLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y - 1, &mut possibilities, &not_allowed);

                            // below can be
                            let allowed = [Field::BelowRight, Field::BelowLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y + 1, &mut possibilities, &not_allowed);

                            // right can be
                            let allowed = [Field::BelowLeft, Field::AboveLeft, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x + 1, y, &mut possibilities, &not_allowed);

                            // left can be
                            let allowed = [Field::AboveLeft, Field::BelowLeft, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x - 1, y, &mut possibilities, &not_allowed);
                        }
                        Field::AboveLeft => {
                            // above can be
                            let allowed = [Field::BelowLeft, Field::BelowRight, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y - 1, &mut possibilities, &not_allowed);

                            // below can be
                            let allowed = [Field::BelowLeft, Field::BelowRight, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x, y + 1, &mut possibilities, &not_allowed);

                            // right can be
                            let allowed = [Field::BelowRight, Field::AboveRight, Field::Vertical];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x + 1, y, &mut possibilities, &not_allowed);

                            // left can be
                            let allowed = [Field::BelowRight, Field::AboveRight, Field::Horizontal];
                            let mut not_allowed = ALL_POSSIBILITIES.to_vec();
                            not_allowed.retain(|&p| !allowed.contains(&p));
                            remove_possibilities(x - 1, y, &mut possibilities, &not_allowed);
                        }
                    }
                }
            }


            for x in 0..width {
                for y in 0..height {
                    if possibilities[y as usize][x as usize].len() == 1 {
                        map[y as usize][x as usize] = possibilities[y as usize][x as usize][0];
                    }
                }
            }

            dbg!(&possibilities[0][1]);
        }

        render(&map);

        let mut print_time = 0;
        for x in 0..width {
            for y in 0..height {
                print_time += map[y as usize][x as usize].print_time(x as usize, y as usize);
            }
        }

        format!("{}", print_time)
    }

    fn part_two(&self, input: &str) -> String {
        format!("{}", "no solution yet")
    }
}

#[cfg(test)]
mod tests {}
