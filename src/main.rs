mod day_01;
mod input;

fn main() {
    let day: u8 = std::env::args()
        .nth(1)
        .expect("usage: cargo run -- <day> [<part>]")
        .parse()
        .expect("day must be a number");

    let result = match day {
        1 => Ok((day_01::part_1(), day_01::part_2())),
        _ => Err("day {day} not implemented"),
    };

    match result {
        Ok((part1, part2)) => {
            println!("Part 1: {part1}");
            println!("Part 2: {part2}");
        }
        Err(msg) => println!("{msg}"),
    }
}
