#[macro_use]
mod test;

mod year2026 {
    test_day!(year2026, day01,
        (sample_day1, part1: 186276, part2: 193050),
        (day1, part1: 33712536, part2: 39373224)
    );
}
