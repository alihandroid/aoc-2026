advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_example_1() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_2() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_3() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 3));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_4() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 4));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_5() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 5));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_6() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 6));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_7() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 7));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_8() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 8));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_9() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 9));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one_example_10() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 10));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, None);
    }
}
