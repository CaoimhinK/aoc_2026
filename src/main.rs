mod day_01;
mod day_02;
mod day_03;
mod input;

fn main() {
    let day: u8 = std::env::args()
        .nth(1)
        .expect("usage: cargo run -- <day> [<part>]")
        .parse()
        .expect("day must be a number");

    let result = match day {
        1 => Ok((day_01::part_1(), day_01::part_2())),
        2 => Ok((day_02::part_1(), day_02::part_2())),
        3 => Ok((day_03::part_1(), day_03::part_2())),
        _ => Err("day {day} not implemented"),
    };

    match result {
        Ok((part1, part2)) => {
            println!("== Day {day} ==");
            println!("Part 1: {part1}");
            println!("Part 2: {part2}");
        }
        Err(msg) => println!("{msg}"),
    }
}
