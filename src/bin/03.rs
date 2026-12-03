advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let mut num_squares = 0;
    let map_size = input.lines().next()?.len();
    let grid = input.as_bytes();
    let is_tree = |row: usize, col: usize| grid[row * (map_size + 1) + col] == b'#';

    let mut columns = vec![Vec::new(); map_size];
    for (col, column) in columns.iter_mut().enumerate() {
        for row in 0..map_size {
            if is_tree(row, col) {
                column.push(row);
            }
        }
    }

    for (col, rows) in columns.iter().enumerate() {
        for (i, &row) in rows.iter().enumerate() {
            for &row2 in &rows[i + 1..] {
                let side = row2 - row;
                if col + side < map_size && is_tree(row, col + side) && is_tree(row2, col + side) {
                    num_squares += 1;
                }
            }
        }
    }

    Some(num_squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut num_squares = 0;
    let map_size = input.lines().next()?.len();
    let grid = input.as_bytes();
    let is_tree = |row: usize, col: usize| grid[row * (map_size + 1) + col] == b'#';

    let mut trees = Vec::new();
    for row in 0..map_size {
        for col in 0..map_size {
            if is_tree(row, col) {
                trees.push((row, col));
            }
        }
    }

    // trees are in reading order, so every later tree is below or to the right on the same row
    for (i, &(row, col)) in trees.iter().enumerate() {
        for &(row2, col2) in &trees[i + 1..] {
            if row2 == row || col2 < col {
                continue;
            }
            let dx = col2 - col;
            let dy = row2 - row;

            // shift both trees by the edge rotated 90 degrees to get the other two corners
            if col >= dy {
                let (row3, col3) = (row + dx, col - dy);
                let (row4, col4) = (row2 + dx, col2 - dy);

                if row4 < map_size && is_tree(row3, col3) && is_tree(row4, col4) {
                    num_squares += 1;
                }
            }
        }
    }

    Some(num_squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_example_1() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_2() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_3() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_4() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_5() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_6() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_7() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_8() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_9() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 9,
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one_example_10() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 10,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two_example_11() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 11,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_example_12() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 12,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_example_13() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 13,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_example_14() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 14,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_example_15() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 15,
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_example_16() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 16,
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_example_17() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 17,
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two_example_18() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 18,
        ));
        assert_eq!(result, Some(196));
    }
}
