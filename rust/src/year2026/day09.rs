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
    // print_grid(&grid);
    fill_deducable(&mut grid);
    // print_grid(&grid);

    cost(&grid)
}

pub fn part2(input: &Input) -> u64 {
    let mut grid = input.clone();
    fill_deducable(&mut grid);

    // print_grid(&grid);

    let mut todo = Vec::new();
    let mut total = 0;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if matches!(grid[i][j], Damaged) {
                todo.push((i, j));
            }
            if !matches!(grid[i][j], Obstruction) {
                total += 1;
            }
        }
    }

    assert!(solve_p2(&mut grid, &todo, total));
    cost(&grid)
}

fn solve_p2(grid: &mut Input, todo: &[(usize, usize)], total: usize) -> bool {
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

            // check for wrong loop
            let mut prev = (i, j);
            let mut pos = (i, j);
            let mut len = 0;
            let wrong_loop = loop {
                let Connection(dirs) = grid[pos.0][pos.1] else {
                    break false;
                };
                let [a, b] = dirs.map(|d| match d {
                    Up => (pos.0 - 1, pos.1),
                    Down => (pos.0 + 1, pos.1),
                    Left => (pos.0, pos.1 - 1),
                    Right => (pos.0, pos.1 + 1),
                });
                (prev, pos) = (pos, if a == prev { b } else { a });
                len += 1;
                if pos == (i, j) {
                    break len < total;
                }
            };
            if !wrong_loop && solve_p2(grid, rest, total) {
                return true;
            }
        }
    }
    grid[i][j] = Damaged;
    false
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
    let mut cost = 0;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            let c = match grid[i][j] {
                Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Down) => 2,
                Connection(dirs) if dirs.contains(&Left) && dirs.contains(&Right) => 3,
                Connection(dirs) if dirs.contains(&Down) && dirs.contains(&Right) => 5,
                Connection(dirs) if dirs.contains(&Down) && dirs.contains(&Left) => 7,
                Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Right) => 11,
                Connection(dirs) if dirs.contains(&Up) && dirs.contains(&Left) => 13,
                _ => 0,
            };
            cost += c * (1 + i + 1000 * j) as u64;
        }
    }
    cost
}
