mod day_1;

fn print_solution<S>(day: usize, part: usize, solution: S)
where
    S: std::fmt::Display,
{
    println!("day {day} (part {part})\n{solution}\n")
}

fn main() {
    print_solution(1, 1, day_1::part_1());
    print_solution(1, 2, day_1::part_2());
}
