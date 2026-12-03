mod day01;
mod day02;
mod day03;

fn main() {
    let [day, part]: [usize; 2] = std::env::args()
        .skip(1)
        .map(|s| s.parse::<usize>().expect("All args are numbers"))
        .collect::<Vec<_>>()
        .try_into()
        .expect("Needs two args <day> <part>");

    let input_file = format!("inputs/day{day:02}.txt");

    let answer = match [day, part] {
        [1, 1] => day01::part1(&input_file),
        [1, 2] => day01::part2(&input_file),

        [2, 1] => day02::part1(&input_file),
        [2, 2] => day02::part2(&input_file),

        [3, 1] => day03::part1(&input_file),
        [3, 2] => day03::part2(&input_file),

        _ => panic!("No solution for day {day} part {part}"),
    };

    println!("Day {day:02} P{part:02} -> {answer}");
}
