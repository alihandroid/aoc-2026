advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let sum = input.lines().fold(0, |acc, line| acc + solve(line));
    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    let sum = solve(input.replace("\n", "").as_str());
    Some(sum)
}

fn solve(line: &str) -> u64 {
    for loop_length in 1..=line.len() {
        let mut instructions = line.as_bytes()[0..loop_length].to_vec();
        let mut valid = true;
        for (i, &c) in line.as_bytes().iter().enumerate() {
            let expected = instructions[i % loop_length];
            if expected == b'?' && c != b'?' {
                instructions[i % loop_length] = c;
                continue;
            }
            if c != expected && c != b'?' {
                valid = false;
                break;
            }
        }
        if valid {
            return loop_length as u64;
        }
    }
    panic!("No valid loop found for line: {}", line);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_example_1() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_one_example_2() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(3));
    }

    #[test]
    fn test_part_one_example_3() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_example_4() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one_example_5() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(4));
    }

    #[test]
    fn test_part_one_example_6() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_example_7() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_example_8() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two_example_9() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 9,
        ));
        assert_eq!(result, Some(16));
    }
}
