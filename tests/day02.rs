use advent_of_code_2026::days::day02::{part1, part2};
use advent_of_code_2026::read_part_example;

#[test]
fn example_part1() {
    for line in read_part_example(2, "Part 1").lines() {
        let mut parts = line.split_whitespace();

        let input = parts.next().unwrap();
        let ans: u32 = parts.next().unwrap().parse().unwrap();

        assert_eq!(part1(input), ans);
    }
}

#[test]
fn example_part2() {
    for line in read_part_example(2, "Part 2").lines() {
        let mut parts = line.split_whitespace();

        let input = parts.next().unwrap();
        let ans: u32 = parts.next().unwrap().parse().unwrap();

        assert_eq!(part2(input), ans);
    }
}