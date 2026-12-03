use advent_of_code_2026::days::day03::{part1, part2};
use advent_of_code_2026::read_part_example;

#[test]
fn example_part1() {
    let answers = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
    for i in 0..answers.len() {
        let input: &str = &read_part_example(3, &format!("Part 1, ex{}", i+1));
        assert_eq!(part1(input), answers[i]);
    }
}

#[test]
fn example_part2() {
    let answers = [1, 1, 1, 1, 6, 6, 5, 196];
    for i in 0..answers.len() {
        let input: &str = &read_part_example(3, &format!("Part 2, ex{}", i+1));
        assert_eq!(part2(input), answers[i]);
    }
}