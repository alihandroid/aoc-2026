advent_of_code::solution!(1);

const MAX_N: usize = 1000;

pub fn part_one(input: &str) -> Option<u64> {
    let numbers = parse_input(input);

    let number_counts = count_numbers(numbers.into_iter());

    let top_three = find_top_three(number_counts, 0, |a, b| a > b);

    Some(top_three.into_iter().map(|x| x.1 as u64).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers = parse_input(input);

    let number_counts = count_numbers(numbers.into_iter());

    let top_three = find_top_three(number_counts, u8::MAX, |a, b| a < b);

    Some(top_three.into_iter().map(|x| x.1 as u64).product())
}

fn parse_input(input: &str) -> impl Iterator<Item = u16> {
    #[cfg(test)]
    const NUM_CHARS: usize = 2;
    #[cfg(not(test))]
    const NUM_CHARS: usize = 3;

    input
        .as_bytes()
        .as_chunks::<{ NUM_CHARS + 1 }>()
        .0
        .iter()
        .map(move |chunk| {
            let mut number = 0;
            for &digit in &chunk[..NUM_CHARS] {
                number *= 10;
                number += (digit - b'0') as u16;
            }
            number
        })
}

fn count_numbers(numbers: impl Iterator<Item = u16>) -> impl Iterator<Item = (u8, u16)> {
    let mut number_counts = [0; MAX_N];

    for number in numbers {
        number_counts[number as usize] += 1;
    }

    number_counts
        .into_iter()
        .enumerate()
        .filter(|(_, count)| *count > 0)
        .map(|(number, count)| (count, number as u16))
}

fn find_top_three(
    number_counts: impl Iterator<Item = (u8, u16)>,
    initial_value: u8,
    cmp: impl Fn(u8, u8) -> bool,
) -> [(u8, u16); 3] {
    let mut top_three = [(initial_value, 0); 3];
    for (count, number) in number_counts {
        if cmp(count, top_three[0].0) {
            top_three[2] = top_three[1];
            top_three[1] = top_three[0];
            top_three[0] = (count, number);
        } else if cmp(count, top_three[1].0) {
            top_three[2] = top_three[1];
            top_three[1] = (count, number);
        } else if cmp(count, top_three[2].0) {
            top_three[2] = (count, number);
        }
    }
    top_three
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
