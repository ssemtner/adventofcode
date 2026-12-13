#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone)]
pub enum Tile {
    Obstruction,
    Damaged,
    Connection([Dir; 2]),
}

impl Tile {
    fn connects(&self, dir: Dir) -> bool {
        matches!(self, Tile::Connection(dirs) if dirs.contains(&dir))
    }
}

type Input = Vec<Vec<Tile>>;

use Dir::*;
use Tile::*;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Obstruction,
                    '.' => Damaged,
                    '|' => Connection([Up, Down]),
                    '-' => Connection([Left, Right]),
                    'F' => Connection([Down, Right]),
                    '7' => Connection([Down, Left]),
                    'L' => Connection([Up, Right]),
                    'J' => Connection([Up, Left]),
                    _ => panic!("invalid character {}", c),
                })
                .collect()
        })
        .collect()
}

pub fn part1(input: &Input) -> u64 {
    let mut grid = input.clone();
    fill_deducable(&mut grid);
    cost(&grid)
}

pub fn part2(input: &Input) -> u64 {
    let mut grid = input.clone();
    fill_deducable(&mut grid);

    let todo: Vec<_> = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter().enumerate().filter_map(move |(j, tile)| {
                if matches!(tile, Damaged) {
                    Some((i, j))
                } else {
                    None
                }
            })
        })
        .collect();

    let mut ends = find_ends(&grid);
    assert!(solve_p2(&mut grid, &mut ends, &todo));
    cost(&grid)
}

fn solve_p2(
    grid: &mut Input,
    ends: &mut Vec<Vec<(usize, usize)>>,
    todo: &[(usize, usize)],
) -> bool {
    let Some((&(i, j), rest)) = todo.split_first() else {
        return true;
    };
    let (conns, unknowns) = sides(grid, i, j);
    let all: Vec<Dir> = conns.iter().chain(&unknowns).copied().collect();

    for a in 0..all.len() {
        for b in a + 1..all.len() {
            let dirs = [all[a], all[b]];
            if conns.iter().any(|d| !dirs.contains(d)) {
                // not pointing back at neighbor
                continue;
            }
            grid[i][j] = Connection(dirs);

            if !neighbors_ok(grid, i, j) {
                continue;
            }

            let Some(old) = join(ends, (i, j), &conns, rest.is_empty()) else {
                continue;
            };
            if solve_p2(grid, ends, rest) {
                return true;
            }
            undo(ends, old);
        }
    }
    grid[i][j] = Damaged;
    false
}

fn neighbors_ok(grid: &Input, i: usize, j: usize) -> bool {
    [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .into_iter()
        .filter_map(|(di, dj)| {
            let ii = i as isize + di;
            let jj = j as isize + dj;
            if ii >= 0 && jj >= 0 && ii < grid.len() as isize && jj < grid[0].len() as isize {
                Some((ii as usize, jj as usize))
            } else {
                None
            }
        })
        .filter(|&(ii, jj)| matches!(grid[ii][jj], Damaged))
        .all(|(ii, jj)| {
            let (conns, unknowns) = sides(grid, ii, jj);
            conns.len() <= 2 && conns.len() + unknowns.len() >= 2
        })
}

type EndChange = [((usize, usize), (usize, usize)); 2];
fn join(
    ends: &mut [Vec<(usize, usize)>],
    x: (usize, usize),
    conns: &[Dir],
    last: bool,
) -> Option<EndChange> {
    let changes = match conns {
        // start a new piece that's just this
        [] => [(x, x), (x, x)],
        // extend p's piece, x replaces p as end
        [d] => {
            let p = step(x, *d);
            let q = ends[p.0][p.1];
            [(x, q), (q, x)]
        }
        // joins 2 pieces
        [dp, dq, ..] => {
            let p = step(x, *dp);
            let q = step(x, *dq);
            let (ep, eq) = (ends[p.0][p.1], ends[q.0][q.1]);
            if ep == q && !last {
                return None;
            }
            [(ep, eq), (eq, ep)]
        }
    };
    let old = changes.map(|(c, _)| (c, ends[c.0][c.1]));
    for (c, e) in changes {
        ends[c.0][c.1] = e;
    }
    Some(old)
}

fn undo(ends: &mut [Vec<(usize, usize)>], old: EndChange) {
    for (c, e) in old.into_iter().rev() {
        ends[c.0][c.1] = e;
    }
}

fn step((i, j): (usize, usize), dir: Dir) -> (usize, usize) {
    match dir {
        Up => (i.wrapping_sub(1), j),
        Down => (i + 1, j),
        Left => (i, j.wrapping_sub(1)),
        Right => (i, j + 1),
    }
}

// ends[i][j] gives other end of path piece that starts at open end (i, j)
fn find_ends(grid: &Input) -> Vec<Vec<(usize, usize)>> {
    let is = |p: (usize, usize), f: fn(&Tile) -> bool| {
        grid.get(p.0).and_then(|row| row.get(p.1)).is_some_and(f)
    };
    let mut ends = vec![vec![(usize::MAX, usize::MAX); grid[0].len()]; grid.len()];
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            let Connection(dirs) = grid[i][j] else {
                continue;
            };
            let open = dirs
                .iter()
                .any(|&d| is(step((i, j), d), |t| matches!(t, Damaged)));
            if !open || ends[i][j].0 != usize::MAX {
                continue;
            }
            let mut prev = (i, j);
            let mut pos = (i, j);
            loop {
                let Connection(dirs) = grid[pos.0][pos.1] else {
                    unreachable!()
                };
                let next = dirs
                    .iter()
                    .map(|&d| step(pos, d))
                    .find(|&p| p != prev && is(p, |t| matches!(t, Connection(_))));
                if let Some(p) = next {
                    prev = pos;
                    pos = p;
                } else {
                    break;
                }
            }
            ends[i][j] = pos;
            ends[pos.0][pos.1] = (i, j);
        }
    }
    ends
}

#[allow(dead_code)]
fn print_grid(grid: &Input) {
    for row in grid {
        for tile in row {
            let c = match tile {
                Obstruction => '#',
                Damaged => '.',
                Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Down) => '|',
                Connection(dirs) if dirs.contains(&Left) && dirs.contains(&Right) => '-',
                Connection(dirs) if dirs.contains(&Down) && dirs.contains(&Right) => 'F',
                Connection(dirs) if dirs.contains(&Down) && dirs.contains(&Left) => '7',
                Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Right) => 'L',
                Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Left) => 'J',
                _ => panic!("invalid connection {:?}", tile),
            };
            print!("{c}");
        }
        println!();
    }
    println!();
}

fn fill_deducable(grid: &mut Input) {
    loop {
        let mut done = true;
        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                // if its damaged, check how many things MUST connect to it
                // if its 2, make that connection
                if matches!(grid[i][j], Tile::Damaged) {
                    let (conns, unknowns) = sides(grid, i, j);

                    if let [a, b] = conns.as_slice() {
                        grid[i][j] = Tile::Connection([*a, *b]);
                        done = false;
                    } else if conns.len() > 2 {
                        panic!("too many connections at {},{}: {:?}", i, j, conns);
                    } else if conns.len() == 1 && unknowns.len() == 1 {
                        grid[i][j] = Tile::Connection([conns[0], unknowns[0]]);
                        done = false;
                    } else if conns.is_empty() && unknowns.len() == 2 {
                        grid[i][j] = Tile::Connection([unknowns[0], unknowns[1]]);
                        done = false;
                    }
                }
            }
        }

        if done {
            break;
        }
    }
}

fn sides(grid: &Input, i: usize, j: usize) -> (Vec<Dir>, Vec<Dir>) {
    let mut conns = Vec::new();
    let mut unknowns = Vec::new();

    if i > 0 {
        if grid[i - 1][j].connects(Dir::Down) {
            conns.push(Dir::Up);
        }
        if matches!(grid[i - 1][j], Tile::Damaged) {
            unknowns.push(Dir::Up);
        }
    }
    if i < grid.len() - 1 {
        if grid[i + 1][j].connects(Dir::Up) {
            conns.push(Dir::Down);
        }
        if matches!(grid[i + 1][j], Tile::Damaged) {
            unknowns.push(Dir::Down);
        }
    }
    if j > 0 {
        if grid[i][j - 1].connects(Dir::Right) {
            conns.push(Dir::Left);
        }
        if matches!(grid[i][j - 1], Tile::Damaged) {
            unknowns.push(Dir::Left);
        }
    }
    if j < grid[i].len() - 1 {
        if grid[i][j + 1].connects(Dir::Left) {
            conns.push(Dir::Right);
        }
        if matches!(grid[i][j + 1], Tile::Damaged) {
            unknowns.push(Dir::Right);
        }
    }
    (conns, unknowns)
}

fn cost(grid: &Input) -> u64 {
    grid.iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, tile)| {
                    let c = match tile {
                        Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Down) => 2,
                        Connection(dirs) if dirs.contains(&Left) && dirs.contains(&Right) => 3,
                        Connection(dirs) if dirs.contains(&Down) && dirs.contains(&Right) => 5,
                        Connection(dirs) if dirs.contains(&Down) && dirs.contains(&Left) => 7,
                        Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Right) => 11,
                        Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Left) => 13,
                        _ => 0,
                    };
                    c * (1 + i + 1000 * j) as u64
                })
                .sum::<u64>()
        })
        .sum()
}
