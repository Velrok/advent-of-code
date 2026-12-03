// The waypoints appear in a repeating pattern of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
// We have a fixed track of
// r -> o -> y -> g -> b -> v -> loop
// 0 -> 1 -> 2 -> 3 -> 4 -> 5 -> loop
//
// idea modulo math
// p_c .. current position
// p_t .. target position
// given:
// p_c = g = 3
// p_t = g = 3
// p_t - p_c = 0 -> special case (can't stand still) -> 6 steps

use std::fs;

use itertools::Itertools;

type Pos = i8;

fn steps(start: Pos, dest: Pos) -> i8 {
    let diff = dest - start;
    if diff <= 0 { 6 + diff } else { diff }
}

pub fn part1(input_file: &str) -> i64 {
    let mut instructions = parse_instructions(input_file);
    instructions.insert(0, 0); // we start at r

    instructions
        .into_iter()
        .tuple_windows()
        .fold(0, |total_step_count, (curr_p, next_p)| {
            total_step_count + (steps(curr_p, next_p) as i64)
        })
}

fn parse_instructions(input: &str) -> Vec<Pos> {
    fs::read_to_string(input)
        .unwrap_or_else(|err| panic!("expected input file at {input}: {err}"))
        .trim_end()
        .chars()
        .map(|line| match line {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            other => panic!("unexpected input: {other:?}"),
        })
        .collect()
}

pub fn part2(input: &str) -> i64 {
    let mut instructions = parse_instructions(input);
    instructions.insert(0, 0); // we start at r

    instructions
        .into_iter()
        .sorted_by_key(|instr| if *instr == 0 { 6 } else { *instr })
        .rev()
        .tuple_windows()
        .fold(0, |total_step_count, (curr_p, next_p)| {
            total_step_count + (steps(curr_p, next_p) as i64)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_simply_move_forward_without_wrap_around() {
        assert_eq!(steps(3, 4), 1);
    }

    #[test]
    fn steps_wrap_round_backwards() {
        assert_eq!(steps(3, 2), 5);
    }

    #[test]
    fn steps_wrap_around_full_circle() {
        assert_eq!(steps(3, 3), 6);
    }
}
