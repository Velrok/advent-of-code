mod day01;

fn main() {
    let [day, part]: [usize; 2] = std::env::args()
        .skip(1)
        .map(|s| s.parse::<usize>().expect("All args are numbers"))
        .collect::<Vec<_>>()
        .try_into()
        .expect("Needs two args <day> <part>");

    let input_file = format!("inputs/day{day:02}.txt");

    match [day, part] {
        [1, 1] => day01::part1(&input_file),
        [1, 2] => day01::part2(&input_file),
        _ => eprintln!("No solution for day {day} part {part}"),
    }
}
