advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let numbers: Vec<u64> = input.lines().filter_map(|line| line.parse().ok()).collect();
    let sorted_mode: Option<Vec<u64>> = create_mode_from_vector(&numbers);
    
    if let Some(sorted_mode) = sorted_mode {
        if sorted_mode.len() >= 3 {
            return Some(sorted_mode[0..3].iter().product());
        }
    }
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers: Vec<u64> = input.lines().filter_map(|line| line.parse().ok()).collect();
    let sorted_mode: Option<Vec<u64>> = create_mode_from_vector(&numbers);

    if let Some(mut sorted_mode) = sorted_mode {
        sorted_mode.reverse();
        if sorted_mode.len() >= 3 {
            return Some(sorted_mode[0..3].iter().product());
        }
    }
    None
}
fn create_mode_from_vector(numbers: &[u64]) -> Option<Vec<u64>> {
    use std::collections::HashMap;
    let mut counts = HashMap::new();
    for &number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }
    let mut counts_vec: Vec<(u64, u64)> = counts.into_iter().collect();
    counts_vec.sort_by(|a, b| b.1.cmp(&a.1));
    if counts_vec.is_empty() {
        None
    } else {
        Some(counts_vec.into_iter().map(|(number, _)| number).collect())
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result,Some(186276) );
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
