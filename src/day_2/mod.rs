// Input
//
// yybboovybrybvvroyorobrbvy
//
// Desired output
//
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
// ^
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//   ^ (+2)
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//         ^ (+6)
// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//           ^ (+2)

pub fn part_1() -> usize {
    let instructions = include_str!("../../inputs/day_2.txt");

    distance(instructions)
}

fn distance(instructions: &str) -> usize {
    let ring = "roygbv";

    let n = ring.len();

    let mut position = 0;
    let mut distance = 0;

    for goal in instructions.trim().chars() {
        let target = ring.find(goal).unwrap();
        distance += (target + n - position - 1) % n + 1;
        position = target;
    }

    distance
}

