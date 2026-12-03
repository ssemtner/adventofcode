use itertools::Itertools;

pub struct Input {
    grid: Vec<Vec<bool>>,
    trees: Vec<(i32, i32)>,
}

impl Input {
    fn has(&self, i: i32, j: i32) -> bool {
        let (Ok(i), Ok(j)) = (usize::try_from(i), usize::try_from(j)) else {
            return false;
        };
        self.grid
            .get(i)
            .and_then(|row| row.get(j))
            .copied()
            .unwrap_or(false)
    }
}

pub fn parse(input: &str) -> Input {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|s| {
            s.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => panic!("bad char in grid"),
                })
                .collect()
        })
        .collect();

    let trees = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .positions(|x| *x)
                .map(move |j| (i as i32, j as i32))
        })
        .collect();

    Input { grid, trees }
}

pub fn part1(input: &Input) -> usize {
    input
        .trees
        .chunk_by(|a, b| a.0 == b.0)
        .map(|row| {
            row.iter()
                .tuple_combinations()
                .filter_map(|(a, b)| {
                    let dj = b.1 - a.1;
                    if a.0 == b.0 && dj > 0 {
                        Some((a, b, dj))
                    } else {
                        None
                    }
                })
                .filter(|&(a, b, dj)| input.has(a.0 + dj, a.1) && input.has(b.0 + dj, b.1))
                .count()
        })
        .sum()
}

pub fn part2(input: &Input) -> usize {
    input
        .trees
        .iter()
        .tuple_combinations()
        .filter_map(|(a, b)| {
            let di = b.0 - a.0;
            let dj = b.1 - a.1;
            if dj > 0 {
                Some((a, b, di, dj))
            } else {
                None
            }
        })
        .filter(|&(a, b, di, dj)| input.has(a.0 + dj, a.1 - di) && input.has(b.0 + dj, b.1 - di))
        .count()
}
