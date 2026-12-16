use anyhow::Result;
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
    
    let hash_positions = lines
        .into_iter()
        .filter_map(|line| line.ok())
        .any(|s| s == "#");

    println!("Hash positions: {:?}", hash_positions);
    Ok(1)
}

fn day_three_part_2<I>(lines: I) -> Result<i32>
where
    I: IntoIterator<Item = io::Result<String>>,
{
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, Cursor};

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
