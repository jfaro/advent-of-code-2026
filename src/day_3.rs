const FOREST: &str = include_str!("../inputs/day3_input.txt");

const TREE: u8= b'#';

pub fn part_1() -> usize {
    tree_count(FOREST)
}

fn tree_count(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.trim().lines().map(str::as_bytes).collect();

    let width = grid.len();

    let mut count = 0;

    for (r, row) in grid.iter().enumerate() {
        for c in 0..width {
            if row[c] != TREE {
                continue;
            }

            for s in 1..(width - r).min(width - c) {
                if row[c + s] == TREE && grid[r + s][c] == TREE && grid[r + s][c + s] == TREE {
                    count += 1;
                }
            }
        }
    }
    
    count
}

#[test]
fn test_tree_count_example_1() {
    let input = r#"#...#
.....
.....
.....
#...#"#;
    assert_eq!(tree_count(input), 1)
}

#[test]
fn test_tree_count_example_2() {
    let input = r#".#..#
.....
.....
.#..#
....."#;
    assert_eq!(tree_count(input), 1)
}

#[test]
fn test_tree_count_example_3() {
    let input = r#".....
.....
.##..
.##..
....."#;
    assert_eq!(tree_count(input), 1)
}

#[test]
fn test_tree_count_example_4() {
    let input = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;
    assert_eq!(tree_count(input), 1)
}

#[test]
fn test_tree_count_example_5() {
    let input = r#"#..#
.##.
.##.
#..#"#;
    assert_eq!(tree_count(input), 2)
}

#[test]
fn test_tree_count_example_6() {
    let input = r#"#...#
.....
..#.#
.....
#.#.#"#;
    assert_eq!(tree_count(input), 2)
}

#[test]
fn test_tree_count_example_7() {
    let input = r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#;
    assert_eq!(tree_count(input), 2)
}

#[test]
fn test_tree_count_example_8() {
    let input = r#".##..
.##.#
.....
#.##.
..##."#;
    assert_eq!(tree_count(input), 2)
}
