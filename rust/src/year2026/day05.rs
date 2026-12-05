use itertools::Itertools;
use winnow::ascii::{dec_uint, multispace0};
use winnow::combinator::{alt, delimited, repeat, separated_pair};
use winnow::Parser;

type Input = Vec<Button>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    fn apply(&self, n: u32) -> u32 {
        match *self {
            Button::Append(x) => n * 10 + x,
            Button::Mul(x) => n * x,
            Button::Div(x) => n / x,
            Button::Replace(a, b) => {
                let mut n = n;
                let mut out = 0;
                let mut place = 1;
                loop {
                    let d = n % 10;
                    out += (if d == a { b } else { d }) * place;
                    place *= 10;
                    n /= 10;
                    if n == 0 {
                        break out;
                    }
                }
            }
            Button::Oct => {
                let mut n = n;
                let mut out = 0;
                let mut place = 1;
                while n != 0 {
                    out += (n % 8) * place;
                    place *= 10;
                    n /= 8;
                }
                out
            }
            Button::Bksp => n / 10,
        }
    }
}

fn parse_button(input: &mut &str) -> winnow::Result<Button> {
    delimited(
        '[',
        alt((
            "oct".value(Button::Oct),
            "bksp".value(Button::Bksp),
            ('*', dec_uint).map(|(_, x)| Button::Mul(x)),
            ('/', dec_uint).map(|(_, x)| Button::Div(x)),
            separated_pair(dec_uint, "->", dec_uint).map(|(a, b)| Button::Replace(a, b)),
            dec_uint.map(Button::Append),
        )),
        ']',
    )
    .parse_next(input)
}

fn parse_buttons(input: &mut &str) -> winnow::Result<Vec<Button>> {
    repeat(0.., delimited(multispace0, parse_button, multispace0)).parse_next(input)
}

pub fn parse(input: &str) -> Input {
    parse_buttons.parse(input).unwrap()
}

pub fn part1(buttons: &Input) -> u32 {
    std::iter::repeat_n(buttons.iter(), 3)
        .multi_cartesian_product()
        .map(|btns| btns.iter().fold(0, |acc, &btn| btn.apply(acc)))
        .sorted()
        .dedup()
        .sum()
}

pub fn part2(buttons: &Input) -> u32 {
    let mut sum = 0;
    let mut seen = [false; 10000];
    let mut stack = vec![0];
    seen[0] = true;

    while let Some(cur) = stack.pop() {
        for btn in buttons {
            let next = btn.apply(cur);
            if next < 10000 && !seen[next as usize] {
                stack.push(next);
                seen[next as usize] = true;
                sum += next;
            }
        }
    }

    sum
}
