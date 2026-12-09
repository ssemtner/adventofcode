use itertools::Itertools;

type Input = (String, usize, usize);

pub fn parse(input: &str) -> Input {
    let (seed, start, length) = input
        .lines()
        .map(|line| line.split_once(":").unwrap().1.trim())
        .collect_tuple()
        .unwrap();

    (
        seed.to_string(),
        start.parse().unwrap(),
        length.parse().unwrap(),
    )
}

fn solve(seed: &[u8], start: usize, length: usize) -> String {
    let start = start - 1;
    (start..start + length)
        .map(|mut pos| {
            while pos >= seed.len() {
                let offset = pos - seed.len();
                let step = ((8 * offset + 1).isqrt() - 1) / 2;
                let block_start = step * (step + 1) / 2;
                let block_offset = offset - block_start;
                pos = 2 * step - block_offset;
            }
            seed[pos] as char
        })
        .collect()
}

pub fn part1(&(ref seed, start, length): &Input) -> String {
    solve(seed.as_bytes(), start, length)
}

pub fn part2(&(ref seed, start, length): &Input) -> String {
    solve(seed.as_bytes(), start + 100_000_000_000_000, length)
}
