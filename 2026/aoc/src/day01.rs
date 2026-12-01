use std::{collections::HashMap, fs};

use aoc::utils;
use itertools::{self, Itertools};

pub fn part1(input_file: &str) {
    let input = &fs::read_to_string(input_file).unwrap();
    let mut grouped: HashMap<u32, isize> = HashMap::new();

    for number in utils::parse::parse_numbers::<u32>(input) {
        *grouped.entry(number).or_default() += 1;
    }
    let answer = grouped
        .iter()
        .sorted_by_key(|(_id, count)| -*count)
        .take(3)
        .fold(1, |acc, (id, _count)| acc * id);
    println!("{answer}");
}

pub fn part2(input_file: &str) {
    let input = &fs::read_to_string(input_file).unwrap();
    let mut grouped: HashMap<u32, isize> = HashMap::new();

    for number in utils::parse::parse_numbers::<u32>(input) {
        *grouped.entry(number).or_default() += 1;
    }
    let answer = grouped
        .iter()
        .sorted_by_key(|(_id, count)| *count)
        .take(3)
        .fold(1, |acc, (id, _count)| acc * id);
    println!("{answer}");
}
