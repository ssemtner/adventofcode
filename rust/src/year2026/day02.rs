use itertools::Itertools;

type Input = Vec<u8>;

pub fn parse(input: &str) -> Input {
    input
        .trim()
        .bytes()
        .map(|x| match x {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => panic!("bad color"),
        })
        .collect()
}

pub fn part1(input: &Input) -> u32 {
    std::iter::once(0)
        .chain(input.iter().copied())
        .tuple_windows()
        .map(|(a, b)| dist(a, b))
        .sum()
}

pub fn part2(input: &Input) -> u32 {
    let mut avail = [0; 6];
    for x in input {
        avail[*x as usize] += 1;
    }
    let mut prev = 0;
    let mut moved = 0;
    for _ in 0..input.len() {
        for offset in 0..6 {
            let key = (prev + 6 - offset) % 6;
            if avail[key] > 0 {
                avail[key] -= 1;
                moved += (6 - offset) as u32;
                prev = key;
                break;
            }
        }
    }
    moved
}

fn dist(a: u8, b: u8) -> u32 {
    ((b + 5 - a) % 6 + 1) as u32
}
