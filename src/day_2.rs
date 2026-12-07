const INSTRUCTIONS: &str = include_str!("../inputs/day2_input.txt");

const RING: &str = "roygbv";

const N: usize = RING.len();

pub fn part_1() -> usize {
    distance(INSTRUCTIONS)
}

pub fn part_2() -> usize {
    distance(&rearrange(INSTRUCTIONS))
}

/// Returns the total distance traveled by following the provided instructions.
fn distance(instructions: &str) -> usize {
    let mut position = 0;
    let mut distance = 0;

    for goal in instructions.trim().chars() {
        let target = RING.find(goal).unwrap();
        distance += (target + N - position - 1) % N + 1;
        position = target;
    }

    distance
}

/// Returns the provided instructions ordered to maximize distance traveled.
fn rearrange(instructions: &str) -> String {
    let mut goals: Vec<char> = instructions.trim().chars().collect();

    // Group equal colors, walking the ring backwards from the start.
    goals.sort_by_key(|&goal| {
        let index = RING.find(goal).unwrap();
        (N - index) % N
    });

    goals.into_iter().collect()
}

#[test]
fn test_rearrange_example_1() {
    let instructions = rearrange("vrvbvg");
    assert_eq!(distance(&instructions), 33);
}

#[test]
fn test_rearrange_example_2() {
    let instructions = rearrange("groovyyoyo");
    assert_eq!(distance(&instructions), 55);
}

#[test]
fn test_rearrange_example_3() {
    let instructions = rearrange("roygbvroygbvroygbv");
    assert_eq!(distance(&instructions), 103);
}