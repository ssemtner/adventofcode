use std::collections::BTreeMap;

use itertools::Itertools;
use winnow::{
    ascii::{dec_int, line_ending, multispace0},
    combinator::{alt, opt, preceded, separated, terminated},
    ModalResult, Parser,
};

#[derive(Debug, Clone)]
pub struct Instruction {
    op: Op,
    cond: Option<Condition>,
}

#[derive(Debug, Clone, Copy)]
pub enum Op {
    Add(i64),
    SubFrom(i64),
}

#[derive(Debug, Clone)]
pub enum Condition {
    Gt(i64),
    Lt(i64),
}

type Input = Vec<Instruction>;

fn parse_op(input: &mut &str) -> ModalResult<Op> {
    alt((
        preceded("acc + ", dec_int).map(Op::Add),
        terminated(dec_int, " - acc").map(Op::SubFrom),
    ))
    .parse_next(input)
}

fn parse_cond(input: &mut &str) -> ModalResult<Condition> {
    alt((
        preceded(" if acc > ", dec_int).map(Condition::Gt),
        preceded(" if acc < ", dec_int).map(Condition::Lt),
    ))
    .parse_next(input)
}

fn parse_instr(input: &mut &str) -> ModalResult<Instruction> {
    preceded("acc = ", (parse_op, opt(parse_cond)))
        .map(|(op, cond)| Instruction { op, cond })
        .parse_next(input)
}

pub fn parse(input: &str) -> Input {
    terminated(separated(1.., parse_instr, line_ending), multispace0)
        .parse(input)
        .unwrap()
}

pub fn part1(input: &Input) -> i64 {
    let mut acc = 2026;
    for instr in input {
        let should_exec = match instr.cond {
            Some(Condition::Gt(x)) => acc > x,
            Some(Condition::Lt(x)) => acc < x,
            None => true,
        };
        if should_exec {
            match instr.op {
                Op::Add(x) => acc += x,
                Op::SubFrom(x) => acc = x - acc,
            }
        }
    }
    acc
}

pub fn part2(input: &Input) -> i64 {
    // close enough
    const INF: i64 = 1 << 62;

    // (low, high, count) means that each in [low, high] has count was to get there
    let mut ranges = vec![(-INF, INF, 1)];

    for instr in input {
        let (cond_low, cond_high) = match instr.cond {
            None => (i64::MIN, i64::MAX),
            Some(Condition::Gt(x)) => (x + 1, i64::MAX),
            Some(Condition::Lt(x)) => (i64::MIN, x - 1),
        };

        let mut pieces = Vec::new();
        for &(low, high, count) in &ranges {
            let exec_low = low.max(cond_low);
            let exec_high = high.min(cond_high);
            if exec_low > exec_high {
                // nothing matches
                pieces.push((low, high, count));
                continue;
            }
            if low < exec_low {
                // piece that doesn't execute
                pieces.push((low, exec_low - 1, count));
            }
            if exec_high < high {
                // upper part that doesn't exec
                pieces.push((exec_high + 1, high, count));
            }
            let (a, b) = match instr.op {
                Op::Add(n) => (exec_low + n, exec_high + n),
                Op::SubFrom(n) => (n - exec_high, n - exec_low),
            };
            pieces.push((a, b, count));
        }

        // merge using left->right up/down changes
        let mut changes: BTreeMap<i64, i64> = BTreeMap::new();
        for &(low, high, count) in &pieces {
            *changes.entry(low).or_insert(0) += count;
            *changes.entry(high + 1).or_insert(0) -= count;
        }
        let mut total = 0;
        ranges = changes
            .iter()
            .tuple_windows()
            .filter_map(|((&pos, &change), (&next, _))| {
                total += change;
                if total > 0 {
                    Some((pos, next - 1, total))
                } else {
                    None
                }
            })
            .collect();
    }

    ranges
        .iter()
        .filter(|&&(low, high, _)| low <= 2026 && high >= 2026)
        .map(|&(_, _, count)| count)
        .sum()
}
