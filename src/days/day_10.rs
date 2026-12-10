use crate::io::read_file_lines;
use crate::problem::Problem;
use std::collections::HashSet;


fn render(map: &Vec<Vec<String>>) {
    for line in map {
        for field in line {
            print!("{}", field);
        }
        println!();
    }
    }
pub struct DayTen {}
impl Problem for DayTen {
    fn part_one(&self, input: &str) -> String {
        let content = read_file_lines(input);

        let mut prod = 1;

        let mut maps = vec![];
        let mut temp_map = vec![];
        for line in content {
            if !line.is_empty() {
                temp_map.push(line.chars().map(|s| s.to_string()).collect::<Vec<String>>());
            } else {
                maps.push(temp_map);
                temp_map = vec![];
            }
        }
        maps.push(temp_map); // add the last one

        for map in maps.iter_mut() {
            let width = map[0].len();
            let height = map.len();

            let mut robots = vec![];

            // find all @
            for x in 0..width {
                for y in 0..height {
                    if map[y][x] == "@" {
                        robots.push((x, y));
                    }
                }
            }

            let mut robots_distance = vec![0; robots.len()];

            while !robots_distance.iter().all(|s| *s != 0) {
                for ((x_start, y_start), count) in robots.iter().zip(robots_distance.iter_mut()) {
                    // already found a shelter
                    if *count != 0 {
                        continue;
                    }

                    // start at the robot start position
                    let mut edge = HashSet::new();
                    edge.insert((*x_start as isize, *y_start as isize));

                    let mut already_visited = edge.clone();

                    let mut steps_count = 0;

                    // repeat until we reach a shelter
                    let mut found_shelter = false;
                    while !found_shelter {
                        let deltas = [(1, 0), (0, -1), (-1, 0), (0, 1)];
                        let mut new_edge = HashSet::new();

                        // for all position in the current edge
                        let mut moved = false;
                        for e in edge.iter() {
                            for delta in deltas.iter() {
                                if e.0 + delta.0 >= 0
                                    && e.0 + delta.0 < width as isize
                                    && e.1 + delta.1 >= 0
                                    && e.1 + delta.1 < height as isize
                                {
                                    let pos = (e.0 + delta.0, e.1 + delta.1);
                                    if map[pos.1 as usize][pos.0 as usize] == "#"
                                        || map[pos.1 as usize][pos.0 as usize] == "@"
                                    {
                                        continue;
                                    }

                                    if !edge.contains(&pos) && !already_visited.contains(&pos) && !new_edge.contains(&pos) {
                                        new_edge.insert(pos);
                                        already_visited.insert(pos);
                                        moved = true;
                                    }
                                }
                            }
                        }
                        if moved {
                            steps_count += 1;
                        }
                        if new_edge.len() == 0 {
                            // ran into dead end, try another robot first
                            println!("dead end. count is {}", steps_count);
                            steps_count = 0;
                            break;
                        }
                        for p in new_edge.iter() {
                            if map[p.1 as usize][p.0 as usize] == "S" {
                                // found shelter
                                found_shelter = true;
                                map[p.1 as usize][p.0 as usize] = "@".to_string();
                            }
                        }
                        edge = new_edge;
                    }
                    *count = steps_count;
                }
            }

            prod *= robots_distance.iter().sum::<i64>();

        }

        format!("{}", prod)
    }

    fn part_two(&self, input: &str) -> String {
        format!("{}", "no solution yet")
    }
}

#[cfg(test)]
mod tests {}
