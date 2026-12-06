use std::collections::HashMap;

use itertools::Itertools;

use crate::util::sample::is_sample;

type Input = Vec<Vec<usize>>;

pub fn parse(input: &str) -> Input {
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in input.lines() {
        let (start, rest) = line.split_once("-").unwrap();
        let start = start.parse().unwrap();
        let ends: Vec<usize> = rest.split(",").map(|s| s.parse().unwrap()).collect();
        for (a, b) in std::iter::once(start).cartesian_product(ends.iter().copied()) {
            graph.entry(a).or_default().push(b);
            graph.entry(b).or_default().push(a);
        }
    }

    // create grid
    let side = graph.len().isqrt();
    let mut grid = vec![vec![0; side]; side];

    let corner = *graph.iter().find(|(_, v)| v.len() == 2).unwrap().0;
    grid[0][0] = corner;
    grid[0][1] = graph[&corner][0];
    grid[1][0] = graph[&corner][1];

    let border_step = |prev: usize, cur: usize| -> usize {
        *graph[&cur]
            .iter()
            .find(|&&x| x != prev && graph[&x].len() < 4)
            .unwrap()
    };
    for i in 2..side {
        grid[0][i] = border_step(grid[0][i - 2], grid[0][i - 1]);
        grid[i][0] = border_step(grid[i - 2][0], grid[i - 1][0]);
    }

    for r in 1..side {
        for c in 1..side {
            let up = grid[r - 1][c];
            let left = grid[r][c - 1];
            let diag = grid[r - 1][c - 1];
            grid[r][c] = *graph[&up]
                .iter()
                .find(|&&x| x != diag && graph[&left].contains(&x))
                .unwrap();
        }
    }

    grid
}

pub fn part1(grid: &Input) -> usize {
    let side = grid.len();

    grid[side / 2][side / 2]
}

const TRANSFORMS: [[[i64; 2]; 2]; 8] = [
    [[1, 0], [0, 1]],
    [[0, -1], [1, 0]],
    [[-1, 0], [0, -1]],
    [[0, 1], [-1, 0]],
    [[-1, 0], [0, 1]],
    [[1, 0], [0, -1]],
    [[0, 1], [1, 0]],
    [[0, -1], [-1, 0]],
];

fn apply(m: [[i64; 2]; 2], x: i64, y: i64) -> (i64, i64) {
    let new_x = m[0][0] * x + m[0][1] * y;
    let new_y = m[1][0] * x + m[1][1] * y;
    (new_x, new_y)
}

pub fn part2(grid: &Input) -> String {
    // (x,y)
    let fixed_1 = if is_sample() { (11, 20) } else { (47, 30) };
    let fixed_2 = if is_sample() { (10, 22) } else { (29, 59) };
    let fixed_3 = if is_sample() { (12, 20) } else { (56, 35) };
    let target_id = if is_sample() { 7 } else { 2026 };

    // find where the fixed points are in the grid
    let pos = |id: usize| -> (i64, i64) {
        for (row, r) in grid.iter().enumerate() {
            if let Some(col) = r.iter().position(|&x| x == id) {
                return (col as i64, row as i64);
            }
        }
        panic!();
    };
    let p1 = pos(1);
    let p2 = pos(2);
    let p3 = pos(3);
    let target = pos(target_id);

    for m in TRANSFORMS {
        let place = |(x, y): (i64, i64)| {
            // translation so that it matches point 1
            let (dx, dy) = apply(m, x - p1.0, y - p1.1);
            (fixed_1.0 + dx, fixed_1.1 + dy)
        };
        if place(p2) == fixed_2 && place(p3) == fixed_3 {
            let (x, y) = place(target);
            return format!("{},{}", x, y);
        }
    }

    "failed".to_string()
}
