use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let numbers = input.lines().map(|line| line.parse::<u64>().unwrap());
    let mut number_counts = HashMap::new();
    for number in numbers {
        *number_counts.entry(number).or_insert(0) += 1;
    }

    let mut top_3 = number_counts
        .iter()
        .map(|(number, count)| (count, number))
        .collect::<Vec<(_, _)>>();
    top_3.sort();
    top_3.reverse();

    Some(top_3[0].1 * top_3[1].1 * top_3[2].1)
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers = input.lines().map(|line| line.parse::<u64>().unwrap());
    let mut number_counts = HashMap::new();
    for number in numbers {
        *number_counts.entry(number).or_insert(0) += 1;
    }

    let mut top_3 = number_counts
        .iter()
        .map(|(number, count)| (count, number))
        .collect::<Vec<(_, _)>>();
    top_3.sort();

    Some(top_3[0].1 * top_3[1].1 * top_3[2].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
