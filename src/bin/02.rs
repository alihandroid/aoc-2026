advent_of_code::solution!(2);

const COLORS: &str = "roygbv";
const NUM_COLORS: u16 = COLORS.len() as u16;

pub fn part_one(input: &str) -> Option<u64> {
    let colors = parse_input(input);
    let mut cursor = 0_u16;

    for next in colors {
        let next = next as u16;
        let current_color = cursor % NUM_COLORS;
        if next == current_color {
            cursor += NUM_COLORS;
        } else {
            cursor += (next + NUM_COLORS - current_color) % NUM_COLORS;
        }
    }

    Some(cursor as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

fn parse_input(input: &str) -> Vec<u8> {
    input.trim().as_bytes().iter().map(|&b| COLORS.as_bytes().iter().position(|&c| c == b).unwrap() as u8).collect::<Vec<u8>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_example_1() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_one_example_2() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_one_example_3() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 3));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_example_4() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 4));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, None);
    }
}
