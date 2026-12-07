mod day_1;
mod day_2;
mod day_3;

fn print_solution<S>(day: usize, part: usize, solution: S)
where
    S: std::fmt::Display,
{
    println!("day {day} (part {part})\n{solution}\n")
}

fn main() {
    print_solution(1, 1, day_1::part_1());
    print_solution(1, 2, day_1::part_2());

    print_solution(2, 1, day_2::part_1());
    print_solution(2, 2, day_2::part_2());

    print_solution(3, 1, day_3::part_1());
}
