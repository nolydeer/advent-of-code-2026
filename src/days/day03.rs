const TREE: char = '#';

/**
 * Count the number of times that four trees occur exactly at the four corners of a grid-aligned square.
 */
pub fn part1(input: &str) -> u32 {
    let grid: Vec<Vec<char>> = create_input_grid(input);
    count_squares_without_rotation(&grid)
}

/**
 * Count the number of times that four trees occur exactly at the four corners of a square, at any rotation.
 */
pub fn part2(input: &str) -> u32 {
    let grid: Vec<Vec<char>> = create_input_grid(input);
    count_squares_with_rotation(&grid)
}

// ======================================================================================================

fn create_input_grid(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line: &str| line.trim().chars().collect())
        .filter(|row: &Vec<char>| !row.is_empty())
        .collect()
}

fn count_squares_without_rotation(grid: &Vec<Vec<char>>) -> u32 {
    let height = grid.len();
    let width = grid[0].len();
    let mut count = 0;

    for y in 0..height {
        for x in 0..width {
            if grid[y][x] != TREE {
                continue;
            }

            for d in 1..(height - y).min(width - x) {
                let top_right = grid[y][x + d] == TREE;
                let bottom_left = grid[y + d][x] == TREE;
                let bottom_right = grid[y + d][x + d] == TREE;

                if top_right && bottom_left && bottom_right {
                    count += 1;
                }
            }
        }
    }

    count
}

fn count_squares_with_rotation(grid: &Vec<Vec<char>>) -> u32 {
    let height = grid.len() as i32;
    let width = grid[0].len() as i32;
    let mut count = 0;

    // To begin, we find the first corner of a potential square.
    for y1 in 0..height {
        for x1 in 0..width {
            if grid[y1 as usize][x1 as usize] != TREE {
                continue;
            }

            // Then, we find a second corner B, to represent the A-B side.
            for y2 in 0..height {
                for x2 in 0..width {
                    if grid[y2 as usize][x2 as usize] != TREE {
                        continue;
                    }

                    // We compute the vector from A to B.
                    let dx = x2 - x1;
                    let dy = y2 - y1;
                    if dx == 0 && dy == 0 {
                        continue;
                    }

                    // We rotate the vector 90 degrees : (dx, dy) -> (-dy, dx).
                    // It's the perpendicular vector with same length.
                    let rx = -dy;
                    let ry = dx;

                    // We calculate the remaining corners !
                    // C = A + rotated vector
                    // D = B + rotated vector
                    let x3 = x1 + rx;
                    let y3 = y1 + ry;
                    let x4 = x2 + rx;
                    let y4 = y2 + ry;

                    // We check if C and D are inside the grid.
                    let is_corner3_in_grid = x3 >= 0 && x3 < width && y3 >= 0 && y3 < height;
                    let is_corner4_in_grid = x4 >= 0 && x4 < width && y4 >= 0 && y4 < height;
                    if !(is_corner3_in_grid && is_corner4_in_grid) {
                        continue;
                    }

                    // Finally, we check if they're both trees.
                    if grid[y3 as usize][x3 as usize] == TREE &&
                       grid[y4 as usize][x4 as usize] == TREE {
                        count += 1;
                    }
                }
            }
        }
    }

    // This function the same square 4 times...
    // [TODO] Optimize this ? Maybe ? Too lazy for that probably.
    count / 4
}