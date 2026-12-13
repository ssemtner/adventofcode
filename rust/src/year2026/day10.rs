use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use fxhash::{FxHashMap, FxHashSet};
use rayon::prelude::*;

#[derive(Debug, Clone, Default)]
pub struct Region {
    walls: Vec<Vec<bool>>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

type Input = Vec<Region>;

pub fn parse(input: &str) -> Input {
    input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .enumerate()
                .map(|(i, line)| {
                    line.chars()
                        .map(|c| match c {
                            '#' => (true, false, false),
                            '.' => (false, false, false),
                            '@' => (false, true, false),
                            'S' => (false, false, true),
                            _ => panic!("bad char: {}", c),
                        })
                        .enumerate()
                        .fold(
                            (Vec::new(), Vec::new(), Vec::new()),
                            |(mut walls, mut robots, mut shelters), (j, (w, r, s))| {
                                walls.push(w);
                                if r {
                                    robots.push((i, j));
                                }
                                if s {
                                    shelters.push((i, j));
                                }
                                (walls, robots, shelters)
                            },
                        )
                })
                .fold(Region::default(), |mut region, (w, r, s)| {
                    region.walls.push(w);
                    region.robots.extend(r);
                    region.shelters.extend(s);
                    region
                })
        })
        .collect()
}

pub fn part1(input: &Input) -> u64 {
    input
        .iter()
        .map(|region| {
            let mut best = u64::MAX;
            for rotate in 0..region.robots.len() {
                let mut region = region.clone();
                region.robots.rotate_left(rotate);

                let mut cost = 0;
                let mut shelters = region.shelters.clone();
                for robot in &region.robots {
                    let mut queue = VecDeque::new();
                    queue.push_back((*robot, 0));
                    let mut visited = FxHashSet::default();
                    visited.insert(*robot);
                    while let Some((pos, dist)) = queue.pop_front() {
                        if shelters.contains(&pos) {
                            cost += dist;
                            shelters.retain(|&s| s != pos);
                            break;
                        }
                        let (i, j) = pos;
                        for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                            let ii = i as isize + di;
                            let jj = j as isize + dj;
                            if ii >= 0
                                && jj >= 0
                                && ii < region.walls.len() as isize
                                && jj < region.walls[0].len() as isize
                                && !region.walls[ii as usize][jj as usize]
                            {
                                let next = (ii as usize, jj as usize);
                                if !visited.contains(&next) {
                                    visited.insert(next);
                                    queue.push_back((next, dist + 1));
                                }
                            }
                        }
                    }
                }

                if cost < best {
                    best = cost;
                }
            }
            best
        })
        .product()
}

pub fn part2(input: &Input) -> u64 {
    input
        .par_iter()
        .map(|region| {
            let m = region.walls.len();
            let n = region.walls[0].len();

            // dist to shelter from every cell
            let mut to_shelter = vec![vec![u32::MAX; n]; m];
            let mut queue = VecDeque::new();
            for &(i, j) in &region.shelters {
                to_shelter[i][j] = 0;
                queue.push_back((i, j));
            }
            while let Some((i, j)) = queue.pop_front() {
                for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let ii = i as isize + di;
                    let jj = j as isize + dj;
                    if ii >= 0
                        && jj >= 0
                        && ii < m as isize
                        && jj < n as isize
                        && !region.walls[ii as usize][jj as usize]
                        && to_shelter[ii as usize][jj as usize] == u32::MAX
                    {
                        to_shelter[ii as usize][jj as usize] = to_shelter[i][j] + 1;
                        queue.push_back((ii as usize, jj as usize));
                    }
                }
            }
            let cell = |(i, j): (usize, usize)| (i * n + j) as u16;
            let cost: Vec<u32> = to_shelter.iter().flatten().copied().collect();

            // moves[dir][cell] is where robot at cell will end if moves in dir
            let mut moves = [
                vec![0u16; m * n],
                vec![0u16; m * n],
                vec![0u16; m * n],
                vec![0u16; m * n],
            ];
            for i in 0..m {
                for j in 0..n {
                    for (d, (di, dj)) in [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().enumerate() {
                        let ii = i as isize + di;
                        let jj = j as isize + dj;
                        if ii >= 0
                            && jj >= 0
                            && ii < m as isize
                            && jj < n as isize
                            && !region.walls[ii as usize][jj as usize]
                        {
                            moves[d][i * n + j] = cell((ii as usize, jj as usize));
                        } else {
                            moves[d][i * n + j] = cell((i, j));
                        }
                    }
                }
            }

            const MAX_ROBOTS: usize = 16;
            let k = region.robots.len();
            assert!(k <= MAX_ROBOTS);
            let mut start = [0u16; MAX_ROBOTS];
            for (slot, &pos) in start.iter_mut().zip(&region.robots) {
                *slot = cell(pos);
            }
            let heuristic =
                |state: &[u16]| state[..k].iter().map(|&c| cost[c as usize]).max().unwrap();

            let mut heap = BinaryHeap::new();
            heap.push((Reverse(heuristic(&start)), 0u32, start));
            let mut best = FxHashMap::default();
            best.insert(start, 0);

            while let Some((_, dist, state)) = heap.pop() {
                if heuristic(&state) == 0 {
                    return dist as u64;
                }
                if dist > best[&state] {
                    continue;
                }
                for dir in &moves {
                    let mut next = state;
                    for c in &mut next[..k] {
                        *c = dir[*c as usize];
                    }
                    let next_dist = dist + 1;
                    if best.get(&next).is_none_or(|&d| next_dist < d) {
                        best.insert(next, next_dist);
                        heap.push((Reverse(next_dist + heuristic(&next)), next_dist, next));
                    }
                }
            }
            panic!("no solution");
        })
        .product()
}
