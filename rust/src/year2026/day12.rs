use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct Room {
    name: u8,
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

type Input = Vec<Room>;

pub fn parse(input: &str) -> Input {
    input
        .split("Room \"")
        .skip(1)
        .map(|room| {
            let name = room.as_bytes()[0];
            let rows: Vec<_> = room
                .lines()
                .skip(1)
                .filter(|line| !line.is_empty())
                .map(|line| line.as_bytes().to_vec())
                .collect();
            let n = rows.len() / 2;

            Room {
                name,
                recursive: rows[..n].to_vec(),
                mundane: rows[n..].to_vec(),
            }
        })
        .collect()
}

pub fn part1(input: &Input) -> u64 {
    let mut index = [0; 256];
    for (i, room) in input.iter().enumerate() {
        index[room.name as usize] = i;
    }

    let mut dists: Vec<[[u64; 4]; 4]> = input
        .iter()
        .map(|room| mundane_dists(&room.mundane))
        .collect();

    for _ in 0..9 {
        dists = expand(input, &index, dists);
    }

    dists[index[b'T' as usize]][3][1]
}

fn doors(n: usize) -> [(usize, usize); 4] {
    [(0, n / 2), (n / 2, n - 1), (n - 1, n / 2), (n / 2, 0)]
}

const STEPS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

fn mundane_dists(grid: &[Vec<u8>]) -> [[u64; 4]; 4] {
    let n = grid.len();
    // doors are just the sides
    let doors = doors(n);
    let mut dists = [[u64::MAX; 4]; 4];

    for a in 0..4 {
        let mut dist = vec![vec![u64::MAX; n]; n];
        let start = doors[a];
        dist[start.0][start.1] = 0;
        let mut q = VecDeque::from([(start.0, start.1)]);
        while let Some((i, j)) = q.pop_front() {
            for (di, dj) in STEPS {
                let ii = i as isize + di;
                let jj = j as isize + dj;
                if ii < 0 || jj < 0 || ii >= n as isize || jj >= n as isize {
                    continue;
                }
                let ii = ii as usize;
                let jj = jj as usize;
                if grid[ii][jj] == b'.' && dist[ii][jj] == u64::MAX {
                    dist[ii][jj] = dist[i][j] + 1;
                    q.push_back((ii, jj));
                }
            }
        }
        for b in 0..4 {
            dists[a][b] = dist[doors[b].0][doors[b].1];
        }
    }

    dists
}

fn expand(rooms: &Input, index: &[usize; 256], prev: Vec<[[u64; 4]; 4]>) -> Vec<[[u64; 4]; 4]> {
    rooms
        .iter()
        .map(|room| {
            let n = room.recursive.len();
            let doors = doors(n);

            let mut dists = [[u64::MAX; 4]; 4];
            for a in 0..3 {
                // [row][col][door]
                let mut dist = vec![vec![[u64::MAX; 4]; n]; n];
                let start = doors[a];
                dist[start.0][start.1][a] = 0;
                // let mut heap = BinaryHeap::from([Reverse((0, start.0, start.1, a))]);
                let mut queue = VecDeque::from([(start.0, start.1, a)]);
                // while let Some(Reverse((d, i, j, door))) = heap.pop() {
                while let Some((i, j, door)) = queue.pop_front() {
                    let d = dist[i][j][door];

                    let prev_dists = &prev[index[room.recursive[i][j] as usize]];

                    // inside this room to its other doors
                    for other in 0..4 {
                        let cost = prev_dists[door][other];
                        if cost != u64::MAX && d + cost < dist[i][j][other] {
                            dist[i][j][other] = d + cost;
                            queue.push_back((i, j, other));
                        }
                    }

                    let (di, dj) = STEPS[door];
                    let ii = i as isize + di;
                    let jj = j as isize + dj;
                    if ii >= 0 && jj >= 0 && ii < n as isize && jj < n as isize {
                        let ii = ii as usize;
                        let jj = jj as usize;
                        let facing = (door + 2) % 4;
                        if d + 1 < dist[ii][jj][facing] {
                            dist[ii][jj][facing] = d + 1;
                            queue.push_back((ii, jj, facing));
                        }
                    }
                }

                for b in 0..4 {
                    let d = dist[doors[b].0][doors[b].1][b];
                    dists[a][b] = d;
                    dists[b][a] = d;
                }
            }

            dists
        })
        .collect()
}

pub fn part2(_input: &Input) -> &str {
    ""
}
