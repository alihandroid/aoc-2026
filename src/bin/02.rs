use std::hint::unreachable_unchecked;

advent_of_code::solution!(2);

const NUM_COLORS: u16 = 6;

pub fn part_one(input: &str) -> Option<u64> {
    let colors = parse_input(input);

    let mut loops = if let Some(first) = colors.first()
        && pos(first) == 0
    {
        1
    } else {
        0
    };

    for [current, next] in colors.array_windows() {
        if pos(next) <= pos(current) {
            loops += 1;
        }
    }
    let distance = loops * NUM_COLORS + pos(colors.last().unwrap_or(&b'r'));

    Some(distance as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let colors = parse_input(input);

    let mut counts = [0; NUM_COLORS as usize];
    for c in 0..NUM_COLORS {
        counts[c as usize] = colors.iter().map(|&b| (pos(&b) == c) as u16).sum();
    }

    let mut distance = colors.len() as u16 * NUM_COLORS;

    let last_color = (1..NUM_COLORS)
        .find(|&c| counts[c as usize] > 0)
        .unwrap_or(NUM_COLORS);

    distance -= NUM_COLORS - last_color;

    Some(distance as u64)
}

fn parse_input(input: &str) -> &[u8] {
    let trimmed_input = input.trim_end();
    trimmed_input.as_bytes()
}

fn pos(char: &u8) -> u16 {
    match char {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unsafe { unreachable_unchecked() },
    }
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
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_one_example_3() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_example_4() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two_example_5() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_example_6() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(33));
    }

    #[test]
    fn test_part_two_example_7() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_example_8() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(103));
    }
}
