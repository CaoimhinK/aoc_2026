use crate::input::get_input;
use std::collections::HashMap;

fn count_ids(content: &str) -> Vec<(&str, usize)> {
    let mut map: HashMap<&str, usize> = HashMap::new();

    for line in content.split("\n") {
        *map.entry(line).or_default() += 1;
    }

    map.into_iter().collect::<Vec<(&str, usize)>>()
}

fn calculate_solution<'a>(ary: impl Iterator<Item = (&'a str, usize)>) -> usize {
    ary.fold(1 as usize, |acc, (id, _)| {
        acc * id.parse::<usize>().expect("Cannot parse ID")
    })
}

pub fn part_1() -> usize {
    let content = get_input!();

    let mut entries = count_ids(&content);

    entries.sort_by(|a, b| b.1.cmp(&a.1));

    let max_three = entries.into_iter().take(3);

    calculate_solution(max_three)
}

pub fn part_2() -> usize {
    let content = get_input!();

    let mut entries = count_ids(&content);

    entries.sort_by(|a, b| a.1.cmp(&b.1));

    let min_three = entries.into_iter().take(3);

    calculate_solution(min_three)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::get_test_solutions;

    #[test]
    fn day_1_test() {
        let solutions = get_test_solutions!();

        let split: Vec<usize> = solutions
            .split("\n")
            .map(|n| n.parse::<usize>().expect("Number could not be parsed"))
            .collect();

        assert_eq!(part_1(), split[0]);
        assert_eq!(part_2(), split[1]);
    }
}
