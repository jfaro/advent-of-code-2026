use std::collections::HashMap;

fn sorted_counts(largest: bool) -> Vec<(u64, u64)> {
    let ids = include_str!("../inputs/day1_input.txt");

    let mut counts = HashMap::<u64, u64>::new();
    for id in ids.lines() {
        let id = id.parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<(u64, u64)> = counts.into_iter().collect();
    if largest {
        sorted.sort_by(|a, b| b.1.cmp(&a.1));
    } else {
        sorted.sort_by(|a, b| a.1.cmp(&b.1));
    }
    sorted
}

pub fn part_1() -> u64 {
    sorted_counts(true)
        .iter()
        .take(3)
        .map(|(id, _)| id)
        .product()
}

pub fn part_2() -> u64 {
    sorted_counts(false)
        .iter()
        .take(3)
        .map(|(id, _)| id)
        .product()
}
