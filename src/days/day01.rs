use std::collections::HashMap;

/**
 * Multiplies together the three IDs which appear most often.
 */
pub fn part1(input: &str) -> u32 {
    let counts = count_ids(input);
    counts.iter().rev().take(3).map(|(id, _)| id).product()
}

/**
 * Multiplies together the three IDs which appear least often.
 */
pub fn part2(input: &str) -> u32 {
    let counts = count_ids(input);
    counts.iter().take(3).map(|(id, _)| id).product()
}

// ======================================================================================================

fn count_ids(input: &str) -> Vec<(u32, u32)> {
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for line in input.lines() {
        let id: u32 = line.parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut list: Vec<(u32, u32)> = counts.into_iter().collect();
    list.sort_by_key(|&(_, count)| count);
    list
}