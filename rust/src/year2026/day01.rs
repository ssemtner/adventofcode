type Input = ([u32; 3], [u32; 3]);

pub fn parse(input: &str) -> Input {
    let mut counts = [0u8; 1000];
    for line in input.lines() {
        counts[line.parse::<usize>().unwrap()] += 1;
    }
    let mut top = [(0u8, 0u32); 3];
    let mut bottom = [(u8::MAX, 0u32); 3];
    for (v, &c) in counts.iter().enumerate().filter(|(_, &c)| c > 0) {
        push(&mut top, (c, v as u32), |a, b| a > b);
        push(&mut bottom, (c, v as u32), |a, b| a < b);
    }
    (top.map(|(_, x)| x), bottom.map(|(_, x)| x))
}

pub fn part1(input: &Input) -> u32 {
    input.0.iter().product()
}

pub fn part2(input: &Input) -> u32 {
    input.1.iter().product()
}

fn push(best: &mut [(u8, u32); 3], item: (u8, u32), f: impl Fn(u8, u8) -> bool) {
    if let Some(i) = best.iter().position(|b| f(item.0, b.0)) {
        best[i..].rotate_right(1);
        best[i] = item;
    }
}
