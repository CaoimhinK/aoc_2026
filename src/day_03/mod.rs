use crate::input::get_input;

pub fn part_1() -> usize {
    let input = get_input!();

    solve_part_1(input)
}

pub fn part_2() -> usize {
    0
}

fn solve_part_1(input: &str) -> usize {
    let mut squares: usize = 0;

    let lines: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    for (i, line) in input.lines().enumerate() {
        for (j, c) in line.char_indices() {
            match c {
                '#' => {
                    for (jj, c) in line.char_indices().skip(j + 1) {
                        if c == '#' {
                            let distance = jj - j;

                            if i + distance >= lines.len() {
                                continue;
                            }

                            let bottom_line = &lines[i + distance];

                            if bottom_line[j] == '#' && bottom_line[jj] == '#' {
                                squares += 1;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{get_input, get_test_solutions};

    #[test]
    fn input_always_square() {
        let inputs = get_input!();

        for block in inputs.split("\n\n") {
            let count = block.lines().count();
            let maybe_line = block.lines().next();

            let length = match maybe_line {
                Some(line) => line.len(),
                None => panic!("Lines are empty!"),
            };

            assert_eq!(count, length);
        }
    }

    #[test]
    fn test_part_1() {
        let solutions = get_test_solutions!();
        let inputs = get_input!();

        for (input, solution) in inputs.split("\n\n").zip(
            solutions
                .lines()
                .map(|line| line.parse::<usize>().expect("Kaputt")),
        ) {
            let result = solve_part_1(input);

            assert_eq!(result, solution);
        }
    }
}
