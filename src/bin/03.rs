use std::collections::HashSet;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid = input.lines().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();
    let mut squares = 0;
    for (row_index, row) in grid.iter().enumerate() {
        for (col_index, &col) in row.iter().enumerate() {
            if col == '#' {
                let steps_to_check = row.len() - col_index;
                for check in 1..steps_to_check {
                    if row_index + check >= grid.len() || col_index + check >= row.len() {
                        break;
                    }
                    if grid[row_index + check][col_index + check] == '#' && grid[row_index][col_index + check] == '#' && grid[row_index + check][col_index] == '#' {
                        squares += 1;
                    }

                }
            }
        }
    }
    Some(squares)
}
fn is_even_and_positive(n: i32) -> bool {
    n >= 0 && n % 2 == 0
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = input.lines().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();
    let mut squares = 0;
    let mut trees = HashSet::new();
    for (row_index, row) in grid.iter().enumerate() {
        for (col_index, &col) in row.iter().enumerate() {
            if col == '#' {
                trees.insert((row_index as i32, col_index as i32));
            }
            
        }
    }
    let points = trees.iter().copied().collect::<Vec<_>>();

    for x in 0..points.len() {
        for y in x + 1..points.len() {
            let p1 = points[x];
            let p2 = points[y];

            let p3_x = (p1.0 + p2.0) - (p2.1 - p1.1);
            let p3_y = (p1.1 + p2.1) + (p2.0 - p1.0);
            let p4_x = (p1.0 + p2.0) + (p2.1 - p1.1);
            let p4_y = (p1.1 + p2.1) - (p2.0 - p1.0);

            if p3_x % 2 != 0 ||
               p3_y % 2 != 0 ||
               p4_x % 2 != 0 ||
               p4_y % 2 != 0 {
                continue;
            }

            if trees.contains(&(p3_x / 2, p3_y / 2)) &&
               trees.contains(&(p4_x / 2, p4_y / 2)) {
                squares += 1;
            }
        }
    }
    // prevent duplicates
    Some(squares / 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        let test = ".#...
....#
.....
#....
...#.";
        assert_eq!(part_two(test), Some(1));
        let test2 = part_two("#.###
.##.#
##.##
.#.#.
.##.#");
        assert_eq!(test2, Some(5));
    }
}
