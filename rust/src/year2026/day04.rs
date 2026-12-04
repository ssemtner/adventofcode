use itertools::Itertools;

type Input = Vec<Vec<u8>>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|line| line.bytes().collect()).collect()
}

pub fn part1(input: &Input) -> usize {
    input.iter().map(|code| smallest_repeat(code)).sum()
}

pub fn part2(input: &Input) -> usize {
    smallest_repeat(&input.concat())
}

fn smallest_repeat(code: &[u8]) -> usize {
    (1..=code.len())
        .find(|&n| {
            (0..n).all(|offset| {
                code[offset..]
                    .iter()
                    .step_by(n)
                    .filter(|&&x| x != b'?')
                    .all_equal()
            })
        })
        .unwrap()
}
