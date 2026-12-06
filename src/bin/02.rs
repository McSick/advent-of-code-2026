advent_of_code::solution!(2);
use std::collections::HashMap;

struct ColorMap {
    map: HashMap<char, u64>,
}

impl Default for ColorMap {
    fn default() -> Self {
        Self {
            map: HashMap::from([
                ('r', 1),
                ('o', 2),
                ('y', 3),
                ('g', 4),
                ('b', 5),
                ('v', 6),
            ]),
        }
    }
}
fn sort_to_longest_distance(mut next: char, mut chars_vector: Vec<char>, color_map: &ColorMap) -> Vec<char> {
    let mut final_vector = vec![next];
    loop {
        let index = find_farthest_next_char_index(next, &chars_vector, color_map);
        if let Some(i) = index {
            next = chars_vector.remove(i);
            final_vector.push(next);
        }
        
        if chars_vector.is_empty() {
            break;
        }
    }  
    final_vector
}
fn find_farthest_next_char_index(current_char: char, chars_vector: &[char], color_map: &ColorMap) -> Option<usize> {
    let mut farthest_index = None;
    let mut max_distance = 0;
    for (i, &c) in chars_vector.iter().enumerate() {
        if let Some(&pos) = color_map.map.get(&c) {
            let distance = if pos > color_map.map[&current_char] {
                pos - color_map.map[&current_char]
            } else {
                6 - (color_map.map[&current_char] - pos)
            };
            if distance > max_distance {
                max_distance = distance;
                farthest_index = Some(i);
            }
        }
    }
    farthest_index
    
}
pub fn part_one(input: &str) -> Option<u64> {
    let color_map = ColorMap::default();
    let chars_vector: Vec<char> = input.chars().collect();
    let total_steps = count_steps_for_vec(chars_vector.clone() , &color_map);
    Some(total_steps)
}
fn count_steps_for_vec(vec: Vec<char>, color_map: &ColorMap) -> u64 {
    let mut total_steps = 0;
    let mut current_pos = 1;
    for c in vec {
        if let Some(&move_to) = color_map.map.get(&c) {
            let steps = if move_to > current_pos {
                move_to - current_pos
            } else {
                6 - (current_pos - move_to)
            };
            current_pos = move_to;
            total_steps += steps;
        }
    }
    total_steps
}

pub fn part_two(input: &str) -> Option<u64> {
    let color_map = ColorMap::default();
    let chars_vector: Vec<char> = input.chars().collect();
        //loop over each character to see if its a good starting one.
    let mut max_distance = 0;

    for check_char in ['r', 'o', 'y', 'g', 'b', 'v'] {
        let mut copy_of_chars_vector = chars_vector.clone();
        let index_of_found = copy_of_chars_vector.iter().position(|&c| c == check_char);
        if let Some(index) = index_of_found {
            let first_char = copy_of_chars_vector.remove(index);
            let sorted_vector = sort_to_longest_distance(first_char, copy_of_chars_vector, &color_map);
            let total_steps = count_steps_for_vec(sorted_vector.clone(), &color_map);
            if total_steps > max_distance {
                max_distance = total_steps;
            }
        }
    
    }

    Some(max_distance) 
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
    
        assert_eq!(result, Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));//rvvvbg
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
        
    }
}
