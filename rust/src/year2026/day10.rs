use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
};

use itertools::Itertools;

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
    let mut diffs = 0;
    let x = input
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
                    let mut visited = HashSet::new();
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
                    diffs += 1;
                    best = cost;
                }
            }
            best
        })
        .product();

    println!("diffs: {}", diffs);

    x
}

pub fn part2(input: &Input) -> u64 {
    let x = input
        .iter()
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
            let heuristic = |state: &[(usize, usize)]| {
                state.iter().map(|&(i, j)| to_shelter[i][j]).max().unwrap()
            };

            let shelters = region.shelters.clone();
            let mut heap = BinaryHeap::new();
            heap.push((
                Reverse(heuristic(&region.robots)),
                0u32,
                region.robots.clone(),
            ));
            let mut visited = HashSet::new();

            while let Some((_, dist, state)) = heap.pop() {
                if heuristic(&state) == 0 {
                    return dist as u64;
                }
                if !visited.insert(state.clone()) {
                    continue;
                }
                for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let mut next = Vec::new();
                    for pos in &state {
                        let &(i, j) = pos;
                        let ii = i as isize + di;
                        let jj = j as isize + dj;
                        if ii >= 0
                            && jj >= 0
                            && ii < region.walls.len() as isize
                            && jj < region.walls[0].len() as isize
                            && !region.walls[ii as usize][jj as usize]
                        {
                            let next_pos = (ii as usize, jj as usize);
                            next.push(next_pos);
                        } else {
                            next.push(*pos);
                        }
                    }

                    if !visited.contains(&next) {
                        heap.push((Reverse(dist + 1 + heuristic(&next)), dist + 1, next));
                    }
                }
            }
            panic!("no solution");
        })
        .collect_vec();

    println!("{:?}", x);

    x.iter().product()
}
