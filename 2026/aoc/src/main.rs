mod day01;

fn main() {
    let [day, part]: [usize; 2] = std::env::args()
        .skip(1)
        .map(|s| s.parse::<usize>().expect("All args are numbers"))
        .collect::<Vec<_>>()
        .try_into()
        .expect("Needs two args <day> <part>");

    match [day, part] {
        [1, 1] => day01::part1(),
        [1, 2] => day01::part2(),
        _ => eprintln!("No solution for day {day} part {part}"),
    }
}
