advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let mut num_squares = 0_u32;
    let map_size = input.lines().next()?.len();

    for square_size in 2..=map_size {
        for row in 0..=map_size - square_size {
            for col in 0..=map_size - square_size {
                if input.as_bytes()[row * (map_size + 1) + col] == b'#'
                    && input.as_bytes()[row * (map_size + 1) + col + square_size - 1] == b'#'
                    && input.as_bytes()[(row + square_size - 1) * (map_size + 1) + col] == b'#'
                    && input.as_bytes()
                        [(row + square_size - 1) * (map_size + 1) + col + square_size - 1]
                        == b'#'
                {
                    num_squares += 1;
                }
            }
        }
    }

    Some(num_squares as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut num_squares = 0_u32;
    let map_size = input.lines().next()?.len();

    for square_offset_x in 1..=map_size as i32 {
        for square_offset_y in 0..=map_size as i32 {
            for row in 0..=map_size - square_offset_x as usize {
                for col in 0..=map_size - square_offset_y as usize {
                    // each edge is rotated 90 deg
                    let edge1 = (square_offset_x, square_offset_y);
                    let edge2 = (square_offset_y, -square_offset_x);
                    let edge3 = (-square_offset_x, -square_offset_y);
                    let edge4 = (-square_offset_y, square_offset_x);

                    let point1 = (row as i32, col as i32);
                    let point2 = (point1.0 + edge1.0, point1.1 + edge1.1);
                    let point3 = (point2.0 + edge2.0, point2.1 + edge2.1);
                    let point4 = (point3.0 + edge3.0, point3.1 + edge3.1);

                    if point2.0 < 0
                        || point2.1 < 0
                        || point3.0 < 0
                        || point3.1 < 0
                        || point4.0 < 0
                        || point4.1 < 0
                    {
                        continue;
                    }

                    if point2.0 as usize >= map_size
                        || point2.1 as usize >= map_size
                        || point3.0 as usize >= map_size
                        || point3.1 as usize >= map_size
                        || point4.0 as usize >= map_size
                        || point4.1 as usize >= map_size
                    {
                        continue;
                    }

                    if input.as_bytes()[point1.0 as usize * (map_size + 1) + point1.1 as usize]
                        == b'#'
                        && input.as_bytes()[point2.0 as usize * (map_size + 1) + point2.1 as usize]
                            == b'#'
                        && input.as_bytes()[point3.0 as usize * (map_size + 1) + point3.1 as usize]
                            == b'#'
                        && input.as_bytes()[point4.0 as usize * (map_size + 1) + point4.1 as usize]
                            == b'#'
                    {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    Some(num_squares as u64)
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
