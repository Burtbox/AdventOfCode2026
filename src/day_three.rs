use anyhow::Result;
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

pub fn main() -> Result<()> {
    let input_path: std::path::PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("day_three_input.txt");

    let answer = day_three_part_1(read_lines(&input_path)?)?;
    println!("Day Three Part 1 answer: {answer}");

    let answer_pt2 = day_three_part_2(read_lines(&input_path)?)?;
    println!("Day Three Part 2 answer: {answer_pt2}");

    Ok(())
}

fn read_lines<P: AsRef<Path>>(filename: &P) -> io::Result<io::Lines<io::BufReader<File>>> {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn day_three_part_1<I>(lines: I) -> Result<i32>
where
    I: IntoIterator<Item = io::Result<String>>,
{
    // 1 find all hash positions in the map e.g. "#...#" is a hash position at 0 and 4 for each line
    // 2 match the hash positions across lines to find squares. A square is defined as four hash positions that form a square shape in the map.
    // two hashes on the same line and two hashes on another line that are the same distance apart as the first two hashes. The four hashes must form a square shape in the map.

    let hash_positions = lines
        .into_iter()
        .filter_map(|line| line.ok())
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(j, c)| (c == '#').then_some((i, j)))
                .into_iter()
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut square_count = 0;
    let hash_position_set = hash_positions.iter().copied().collect::<HashSet<_>>();

    for first_index in 0..hash_positions.len() {
        for second_index in first_index + 1..hash_positions.len() {
            let (row1, col1) = hash_positions[first_index];
            let (row2, col2) = hash_positions[second_index];
            let (top_row, left_col, bottom_row, right_col) = if row1 < row2 && col1 < col2 {
                (row1, col1, row2, col2)
            } else if row2 < row1 && col2 < col1 {
                (row2, col2, row1, col1)
            } else {
                continue;
            };

            if bottom_row - top_row == right_col - left_col
                && hash_position_set.contains(&(top_row, right_col))
                && hash_position_set.contains(&(bottom_row, left_col))
            {
                square_count += 1;
            }
        }
    }

    // println!("Hash positions: {:?}", hash_positions);
    // println!("Square count: {}", square_count);
    Ok(square_count)
}

fn day_three_part_2<I>(lines: I) -> Result<i32>
where
    I: IntoIterator<Item = io::Result<String>>,
{

    // TODO: Implement part 2 logic here. The logic for part 2 is currently the same as part 1, 
    let hash_positions = lines
        .into_iter()
        .filter_map(|line| line.ok())
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(j, c)| (c == '#').then_some((i, j)))
                .into_iter()
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut square_count = 0;
    let hash_position_set = hash_positions.iter().copied().collect::<HashSet<_>>();

    for first_index in 0..hash_positions.len() {
        for second_index in first_index + 1..hash_positions.len() {
            let (row1, col1) = hash_positions[first_index];
            let (row2, col2) = hash_positions[second_index];
            let (top_row, left_col, bottom_row, right_col) = if row1 < row2 && col1 < col2 {
                (row1, col1, row2, col2)
            } else if row2 < row1 && col2 < col1 {
                (row2, col2, row1, col1)
            } else {
                continue;
            };

            if bottom_row - top_row == right_col - left_col
                && hash_position_set.contains(&(top_row, right_col))
                && hash_position_set.contains(&(bottom_row, left_col))
            {
                square_count += 1;
            }
        }
    }

    println!("Hash positions: {:?}", hash_positions);
    println!("Square count: {}", square_count);
    Ok(square_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, Cursor};

    mod part_one {
        use super::*;
        fn count_squares(input: &str) -> Result<i32> {
            day_three_part_1(Cursor::new(input).lines())
        }

        #[test]
        fn part_one_finds_square_at_map_corners() {
            let input = "#...#
.....
.....
.....
#...#";
            assert_eq!(count_squares(input).unwrap(), 1);
        }

        #[test]
        fn part_one_finds_square_offset_from_map_edge() {
            let input = ".#..#
.....
.....
.#..#
.....";
            assert_eq!(count_squares(input).unwrap(), 1);
        }

        #[test]
        fn part_one_finds_filled_two_by_two_square() {
            let input = ".....
.....
.##..
.##..
.....";
            assert_eq!(count_squares(input).unwrap(), 1);
        }

        #[test]
        fn part_one_finds_square_in_irregular_map() {
            let input = "#.###
.##.#
##.##
.#.#.
.##.#";
            assert_eq!(count_squares(input).unwrap(), 1);
        }

        #[test]
        fn part_one_counts_two_squares_in_map_a() {
            let input = "#..#
.##.
.##.
#..#";
            assert_eq!(count_squares(input).unwrap(), 2);
        }

        #[test]
        fn part_one_counts_two_squares_in_map_b() {
            let input = "#...#
.....
..#.#
.....
#.#.#";
            assert_eq!(count_squares(input).unwrap(), 2);
        }

        #[test]
        fn part_one_counts_two_squares_in_map_c() {
            let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
            assert_eq!(count_squares(input).unwrap(), 2);
        }

        #[test]
        fn part_one_counts_two_squares_in_map_d() {
            let input = ".##..
.##.#
.....
#.##.
..##.";
            assert_eq!(count_squares(input).unwrap(), 2);
        }

        #[test]
        fn part_one_counts_small_and_large_squares() {
            let input = "#.#.#
.....
#.#.#
.....
#.#.#";
            assert_eq!(count_squares(input).unwrap(), 5);
        }

        #[test]
        fn part_one_counts_all_squares_in_filled_map() {
            let input = "#####
#####
#####
#####
#####";
            assert_eq!(count_squares(input).unwrap(), 30);
        }
    }

    mod part_two {
        use super::*;
        fn count_squares(input: &str) -> Result<i32> {
            day_three_part_2(Cursor::new(input).lines())
        }

        #[test]
        fn part_two_returns_one_a() {
            let input = "#...#
.....
.....
.....
#...#";
            assert_eq!(count_squares(input).unwrap(), 1);
        }

        #[test]
        fn part_two_returns_one_b() {
            let input = ".#...
....#
.....
#....
...#.";
            assert_eq!(count_squares(input).unwrap(), 1);
        }

        #[test]
        fn part_two_returns_one_c() {
            let input = "..#..
.....
#...#
.....
..#..";
            assert_eq!(count_squares(input).unwrap(), 1);
        }

        #[test]
        fn part_two_returns_one_d() {
            let input = "....#..
.......
#......
.......
......#
.......
..#....";
            assert_eq!(count_squares(input).unwrap(), 1);
        }

        #[test]
        fn part_two_returns_six_a() {
            let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
            assert_eq!(count_squares(input).unwrap(), 6);
        }

        #[test]
        fn part_two_returns_six_b() {
            let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
            assert_eq!(count_squares(input).unwrap(), 6);
        }

        #[test]
        fn part_two_returns_five_b() {
            let input = "#.###
.##.#
##.##
.#.#.
.##.#";
            assert_eq!(count_squares(input).unwrap(), 5);
        }

        #[test]
        fn part_two_returns_196() {
            let input = "#######
#######
#######
#######
#######
#######
#######";
            assert_eq!(count_squares(input).unwrap(), 196);
        }
    }
}
