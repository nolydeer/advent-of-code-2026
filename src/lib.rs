use std::fs;

pub fn read_input(day: u8) -> String {
    fs::read_to_string(format!("inputs/day{day:02}.txt"))
        .expect("Could not read input file")
}

pub fn read_example(day: u8) -> String {
    fs::read_to_string(format!("examples/day{day:02}.txt"))
        .expect("Could not read example file")
}

pub fn read_part_example(day: u8, part: &str) -> String {
    read_example(day)
        .split(&format!("{part}:"))
        .nth(1)
        .unwrap()
        .split("\nPart ")
        .next()
        .unwrap()
        .trim()
        .to_string()
}

pub mod days;