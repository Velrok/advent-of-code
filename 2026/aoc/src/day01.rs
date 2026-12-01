use std::fs;

use aoc::utils;
use itertools::{self, Itertools};

pub fn part1(input_file: &str) -> i64 {
    let input = &fs::read_to_string(input_file).unwrap();

    utils::parse::parse_numbers::<u32>(input)
        .iter()
        .counts()
        .iter()
        .k_largest_by_key(3, |(_id, count)| **count)
        .map(|(id, _count)| i64::from(**id))
        .product::<i64>()
}

pub fn part2(input_file: &str) -> i64 {
    let input = &fs::read_to_string(input_file).unwrap();

    utils::parse::parse_numbers::<u32>(input)
        .iter()
        .counts()
        .iter()
        .k_smallest_by_key(3, |(_id, count)| **count)
        .map(|(id, _count)| i64::from(**id))
        .product::<i64>()
}
