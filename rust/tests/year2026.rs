#[macro_use]
mod test;

mod year2026 {
    test_day!(year2026, day01,
        (sample_day1, part1: 186276, part2: 193050),
        (day1, part1: 33712536, part2: 39373224)
    );

    test_day!(year2026, day02,
        (sample_day2part1, part1: 16),
        (sample_day2part2, part2: 32),
        (day2, part1: 3600, part2: 5911)
    );

    test_day!(year2026, day03,
        (sample_day3sample1, part1: 2),
        (sample_day3sample2, part1: 30),
        (sample_day3sample3, part2: 1),
        (sample_day3sample4, part2: 196),
        (day3, part1: 290, part2: 1115)
    );

    test_day!(year2026, day04,
        (sample_day4part1, part1: 16),
        (sample_day4part2, part2: 16),
        (day4, part1: 7897, part2: 1589)
    );

    test_day!(year2026, day05,
        (sample_day5, part1: 4268, part2: 35332647),
        (day5, part1: 21037, part2: 40146633)
    );

    test_day!(year2026, day06,
        (sample_day6, part1: 6, part2: "12,22".to_string()),
        (day6, part1: 1552, part2: "28,53".to_string())
    );

    test_day!(year2026, day07,
        (sample_day7, part1: "10185,13797".to_string()),
        (day7, part1: "15794,14080", part2: "11968,14206")
    );

    test_day!(year2026, day08,
        (sample_day8, part1: "dceacbed", part2: "edebcaac"),
        (day8, part1: "jcmdfshfthmdftjc", part2: "htfshjcfdfshjcmd")
    );

    test_day!(year2026, day09,
        (sample_day9, part1: 290521, part2: 662985),
        (day9, part1: 7968773085, part2: 8783166222)
    );

    test_day!(year2026, day10,
        (sample_day10, part1: 48384, part2: 34*16*21),
        (day10, part1: 53973319680, part2: 1120801500)
    );

    test_day!(year2026, day11,
        (sample_day11, part1: 3545, part2: 40),
        (day11, part1: 22731085, part2: 143417555920076)
    );

    test_day!(year2026, day12,
        (sample_day12, part1: 19472200),
        (day12, part1: 960306442706122)
    );
}
