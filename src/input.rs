macro_rules! get_input {
    () => {{
        #[cfg(test)]
        let content = include_str!("inputs/test_input.txt");
        #[cfg(not(test))]
        let content = include_str!("inputs/input.txt");
        content
    }};
}

pub(crate) use get_input;

#[cfg(test)]
macro_rules! get_test_solutions {
    () => {
        include_str!("inputs/test_solutions.txt")
    };
}

#[cfg(test)]
pub(crate) use get_test_solutions;
