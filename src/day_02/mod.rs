use crate::input::get_input;

const WAYPOINT_COUNT: isize = 6;

fn waypoint_to_number<'a>(waypoint: char) -> Result<isize, &'a str> {
    match waypoint {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err("Unknown Waypoint"),
    }
}
fn waypoint_comp_number<'a>(waypoint: char) -> Result<usize, &'a str> {
    match waypoint {
        'r' => Ok(6),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err("Unknown Waypoint"),
    }
}

fn distance_to_next_waypoint(
    current_waypoint_number: &isize,
    next_waypoint_number: &isize,
) -> usize {
    if current_waypoint_number == next_waypoint_number {
        WAYPOINT_COUNT as usize
    } else {
        (next_waypoint_number - current_waypoint_number).rem_euclid(WAYPOINT_COUNT) as usize
    }
}

fn rearrange_string(s: &str) -> Vec<char> {
    let mut arranged: Vec<char> = s.chars().collect();

    arranged.sort_by(|a, b| {
        let num1 = waypoint_comp_number(*b);
        let num2 = waypoint_comp_number(*a);

        num1.cmp(&num2)
    });

    arranged
}

fn solve_part_1(content: &str) -> usize {
    let mut distance: usize = 0;
    let mut current_waypoint_number: isize = 0; // red waypoint

    content.chars().for_each(|c| {
        let num = match waypoint_to_number(c) {
            Ok(n) => n,
            Err(msg) => {
                panic!("{msg}")
            }
        };

        distance += distance_to_next_waypoint(&current_waypoint_number, &num);

        current_waypoint_number = num;
    });

    distance
}

fn solve_part_2(content: &str) -> usize {
    let mut distance: usize = 0;
    let mut current_waypoint_number: isize = 0; // red waypoint

    let waypoints = rearrange_string(content);

    for c in waypoints {
        let num = match waypoint_to_number(c) {
            Ok(n) => n,
            Err(msg) => {
                panic!("{msg}")
            }
        };

        distance += distance_to_next_waypoint(&current_waypoint_number, &num);

        current_waypoint_number = num;
    }

    distance
}

pub fn part_1() -> usize {
    let content = get_input!();

    solve_part_1(content)
}

pub fn part_2() -> usize {
    let content = get_input!();

    solve_part_2(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::get_test_solutions;

    #[test]
    fn waypoints_work() {
        assert_eq!(distance_to_next_waypoint(&0, &3), 3);
        assert_eq!(distance_to_next_waypoint(&3, &1), 4);
        assert_eq!(distance_to_next_waypoint(&(WAYPOINT_COUNT - 1), &0), 1);
        assert_eq!(distance_to_next_waypoint(&0, &5), 5);
    }

    #[test]
    fn waypoints_distance_to_self() {
        assert_eq!(distance_to_next_waypoint(&0, &0), WAYPOINT_COUNT as usize);
    }

    #[test]
    fn rearranging_works() {
        let rearranged: String = rearrange_string("vrvbvg").iter().collect();

        assert_eq!(rearranged, "rvvvbg");
    }

    #[test]
    fn day_2_test() {
        let solution_content = get_test_solutions!();
        let test_inputs = get_input!();

        let inputs: Vec<(&str, &str)> = test_inputs
            .lines()
            .map(|line| {
                let part_input: Vec<&str> = line.split(",").collect();

                assert_eq!(part_input.iter().count(), 2);

                (part_input[0], part_input[1])
            })
            .collect();

        let solutions: Vec<(usize, usize)> = solution_content
            .lines()
            .map(|s| {
                let part_solutions: Vec<&str> = s.split(",").collect();

                assert_eq!(part_solutions.iter().count(), 2);

                let one = part_solutions[0]
                    .parse::<usize>()
                    .expect("Number could not be parsed");
                let two = part_solutions[1]
                    .parse::<usize>()
                    .expect("Number could not be parsed");

                (one, two)
            })
            .collect();

        for ((input_one, input_two), (one, two)) in inputs.iter().zip(solutions) {
            assert_eq!(solve_part_1(*input_one), one);
            assert_eq!(solve_part_2(*input_two), two);
        }
    }
}
