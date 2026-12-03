const WAYPOINTS: &str = "roygbv";

/**
 * Calculates the total travel distance along a circular circuit `WAYPOINTS` following the program `input`.
 */
pub fn part1(input: &str) -> u32 {
    let mut curr: usize = 0;
    let mut total_distance: u32 = 0;

    for instruction in input.chars() {
        let next: usize = WAYPOINTS.find(instruction).unwrap();
        let distance: usize = (next + WAYPOINTS.len() - curr) % WAYPOINTS.len();

        if distance == 0 {
            total_distance += WAYPOINTS.len() as u32;
        } else {
            total_distance += distance as u32;
        }

        curr = next;
    }

    total_distance
}

/**
 * Find an arrangement to maximize the program total travel distance.
 */
pub fn part2(input: &str) -> u32 {
    let waypoints_rotated = format!("{}{}", &WAYPOINTS[..1], &WAYPOINTS[1..].chars().rev().collect::<String>()); // roygbv -> rvbgyo
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|c| waypoints_rotated.find(*c).unwrap());

    let sorted_chars: String = chars.into_iter().collect();
    part1(&sorted_chars)
}