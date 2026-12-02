use advent_of_code_2026::days::day01::{part1, part2};
use advent_of_code_2026::read_example;

#[test]
fn example_part1() {
    assert_eq!(part1(&read_example(1)), 186276);
}

#[test]
fn example_part2() {
    assert_eq!(part2(&read_example(1)), 193050);
}