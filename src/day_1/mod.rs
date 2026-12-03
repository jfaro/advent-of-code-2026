use std::collections::HashMap;

pub fn part_1() -> u64 {
    let ids = include_str!("../../inputs/day_1.txt");

    let mut counts = HashMap::<u64, u64>::new();
    for id in ids.lines() {
        let id = id.parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<(u64, u64)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    sorted.iter().take(3).map(|(id, _)| id).product()
}
