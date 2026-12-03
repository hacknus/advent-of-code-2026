use crate::io::read_file_lines;
use crate::problem::Problem;
use ndarray::{Array2, ArrayViewMut2, s};

pub struct DayThree {}

pub fn find_square(map: &ArrayViewMut2<u32>) -> u32 {
    if *map.get((0, 0)).unwrap() != 1 {
        // not a start of a square
        return 0;
    }

    let nx = map.dim().0;
    let mut count = 0;
    for x in 1..nx {
        // upper right corner found
        if *map.get((0, x)).unwrap_or(&0) == 1 {
            // lower right corner found
            if *map.get((x, x)).unwrap_or(&0) == 1 {
                // lower left corner found
                if *map.get((x, 0)).unwrap_or(&0) == 1 {
                    count += 1;
                }
            }
        }
    }

    count
}

pub fn find_rotated_square(map: &ArrayViewMut2<u32>) -> u32 {
    let nx = map.dim().1;
    let ny = map.dim().0;
    let mut count = 0;
    let mut left_y_at_x0 = 0;
    let mut dx = 0;
    let mut dy = 0;
    for y in 0..ny {
        if *map.get((y, 0)).unwrap_or(&0) == 1 {
            left_y_at_x0 = y;
            for yi in 0..ny {
                for x in 1..nx {
                    // top corner found
                    if *map.get((yi, x)).unwrap_or(&0) == 1 {
                        if left_y_at_x0 < yi {
                            continue;
                        }
                        dy = left_y_at_x0 - yi;
                        dx = x;

                        // right corner found
                        if *map.get((yi + dx, x + dy)).unwrap_or(&0) == 1 {
                            // bottom corner found

                            if *map.get((left_y_at_x0 + dx, dy)).unwrap_or(&0) == 1 {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    count
}

impl Problem for DayThree {
    fn part_one(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let dim = content.len();
        let mut map = Array2::zeros((dim, dim));

        for y in 0..dim {
            for (x, s) in content[y].char_indices() {
                map[[y, x]] = if s == '#' { 1 } else { 0 };
            }
        }

        let mut res = 0;
        for y in 0..dim {
            for x in 0..dim {
                let slice = map.slice_mut(s![y..dim, x..dim]);
                res += find_square(&slice);
            }
        }

        format!("{}", res)
    }

    fn part_two(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let dim = content.len();
        let mut map = Array2::zeros((dim, dim));

        for y in 0..dim {
            for (x, s) in content[y].char_indices() {
                map[[y, x]] = if s == '#' { 1 } else { 0 };
            }
        }

        let mut res = 0;
        for x in 0..dim {
            let slice = map.slice_mut(s![0..dim, x..dim]);
            res += find_rotated_square(&slice);
        }

        format!("{}", res)
    }
}

#[cfg(test)]
mod tests {}
