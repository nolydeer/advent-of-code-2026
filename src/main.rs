use advent_of_code_2026::{days, read_input};

fn main() {
    let day : u8 = std::env::args()
        .nth(1)
        .expect("Usage: cargo run --release -- <day>")
        .parse()
        .expect("Day must be a number");

    let input = read_input(day);

    let (p1, p2) = match day {
        1 => (days::day01::part1(&input), days::day01::part2(&input)),
        2 => (days::day02::part1(&input), days::day02::part2(&input)),
        3 => (days::day03::part1(&input), days::day03::part2(&input)),
        _ => panic!("Day {day} not implemented"),
    };

    println!("Solutions of day {}:", day);
    println!("  -> Part 1: {p1}");
    println!("  -> Part 2: {p2}");
}
