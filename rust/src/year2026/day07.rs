use std::collections::HashMap;

use microlp::{ComparisonOp, Problem, Variable};
use winnow::{
    ascii::{alpha1, digit1, multispace0, multispace1},
    combinator::{alt, delimited, opt, preceded, repeat, separated_pair, terminated},
    ModalResult, Parser,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction<'a> {
    At((i32, i32)),
    From(&'a str, (i32, i32)),
    Between(&'a str, &'a str),
}

type Input<'a> = Vec<(&'a str, Instruction<'a>)>;

fn parse_ident<'a>(input: &mut &'a str) -> ModalResult<&'a str> {
    alpha1.parse_next(input)
}

fn parse_signed(input: &mut &str) -> ModalResult<i32> {
    (opt(alt(('+', '-'))), digit1)
        .take()
        .parse_to()
        .parse_next(input)
}

fn parse_coords(input: &mut &str) -> ModalResult<(i32, i32)> {
    separated_pair(parse_signed, ",", parse_signed).parse_next(input)
}

fn parse_instruction<'a>(input: &mut &'a str) -> ModalResult<(&'a str, Instruction<'a>)> {
    (
        terminated(parse_ident, (multispace1, "is", multispace1)),
        alt((
            preceded(("at", multispace1), parse_coords).map(Instruction::At),
            separated_pair(
                parse_coords,
                (multispace1, "from", multispace1),
                parse_ident,
            )
            .map(|(offset, base)| Instruction::From(base, offset)),
            preceded(
                ("between", multispace1),
                separated_pair(parse_ident, (multispace1, "and", multispace1), parse_ident),
            )
            .map(|(a, b)| Instruction::Between(a, b)),
        )),
    )
        .parse_next(input)
}

pub fn parse<'a>(input: &'a str) -> Input<'a> {
    repeat(0.., delimited(multispace0, parse_instruction, multispace0))
        .parse(input)
        .unwrap()
}

pub fn part1(input: &Input) -> String {
    let mut known = HashMap::new();
    let (x, y) = find(
        "SHOVEL",
        &input.iter().map(|(k, v)| (*k, v.clone())).collect(),
        &mut known,
    );
    format!("{x},{y}")
}

// I guess this works for part 1 but converting it into a hashmap is wrong for the other part
// Not sure if everybody has an input that everything for part 1 only has 1 instruction
fn find<'a>(
    goal: &'a str,
    instrs: &'a HashMap<&'a str, Instruction<'a>>,
    known: &mut HashMap<&'a str, (i32, i32)>,
) -> (i32, i32) {
    if let Some(res) = known.get(goal) {
        return *res;
    }

    let res = match instrs[goal] {
        Instruction::At(res) => res,
        Instruction::From(base, offset) => {
            let base = find(base, instrs, known);
            (base.0 + offset.0, base.1 + offset.1)
        }
        Instruction::Between(a, b) => {
            let a = find(a, instrs, known);
            let b = find(b, instrs, known);
            (a.0.midpoint(b.0), a.1.midpoint(b.1))
        }
    };

    known.insert(goal, res);

    res
}

// will come back and make this faster later
pub fn part2(input: &Input) -> String {
    let mut p = Problem::new(microlp::OptimizationDirection::Minimize);
    let mut vars = HashMap::new();

    for (name, instr) in input {
        let a = var(name, &mut p, &mut vars);
        match *instr {
            Instruction::At((x, y)) => {
                p.add_constraint([(a.0, 1.0)], ComparisonOp::Eq, x as f64);
                p.add_constraint([(a.1, 1.0)], ComparisonOp::Eq, y as f64);
            }
            Instruction::From(b, (dx, dy)) => {
                // A - B = (dx, dy)
                let b = var(b, &mut p, &mut vars);
                p.add_constraint([(a.0, 1.0), (b.0, -1.0)], ComparisonOp::Eq, dx as f64);
                p.add_constraint([(a.1, 1.0), (b.1, -1.0)], ComparisonOp::Eq, dy as f64);
            }
            Instruction::Between(b, c) => {
                // 2A - B - C = 0
                let b = var(b, &mut p, &mut vars);
                let c = var(c, &mut p, &mut vars);
                p.add_constraint(
                    [(a.0, 2.0), (b.0, -1.0), (c.0, -1.0)],
                    ComparisonOp::Eq,
                    0.0,
                );
                p.add_constraint(
                    [(a.1, 2.0), (b.1, -1.0), (c.1, -1.0)],
                    ComparisonOp::Eq,
                    0.0,
                );
            }
        }
    }

    let solution = p.solve().unwrap();
    let (x, y) = vars["X"];

    format!(
        "{},{}",
        solution.var_value_rounded(x),
        solution.var_value_rounded(y)
    )
}

fn var<'a>(
    name: &'a str,
    p: &mut Problem,
    vars: &mut HashMap<&'a str, (Variable, Variable)>,
) -> (Variable, Variable) {
    *vars.entry(name).or_insert_with(|| {
        let free = (f64::NEG_INFINITY, f64::INFINITY);
        (p.add_var(0.0, free), p.add_var(0.0, free))
    })
}
