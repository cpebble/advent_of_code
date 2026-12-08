use std::fmt::Display;
use std::rc::Rc;
use utils;

type Number = usize;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Button {
    Append(Number),
    Mul(Number),
    Div(Number),
    Replace(Number, Number),
    Octal,
    Bksp,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum ParseErr {
    UnexpectedChar(char, char),
    UnexpectedEOF(&'static str),
    UnexpectedErr(&'static str),
}

type Parser<'a, A> = Result<(A, &'a str), ParseErr>;
type ParserFn<A> = fn(&str) -> Parser<A>;

/// .
fn parse_num(value: &str) -> Parser<'_, Number> {
    if value.is_empty() {
        return Err(ParseErr::UnexpectedEOF("Number"));
    }
    let dig: String = value.chars().take_while(|c| c.is_ascii_digit()).collect();
    if dig.is_empty() {
        return Err(ParseErr::UnexpectedChar('9', value.chars().next().unwrap()));
    }
    let rest = &value[dig.len()..];
    match dig.parse::<Number>() {
        Ok(i) => Ok((i, rest)),
        Err(err) => Err(ParseErr::UnexpectedErr("ParseIntErr")),
    }
}
fn parse_mul(line: &str) -> Parser<'_, Button> {
    let (_, line) = expect('*', line)?;
    let (dig, line) = parse_num(line)?;
    Ok((Button::Mul(dig), line))
}
fn parse_div(line: &str) -> Parser<'_, Button> {
    let (_, line) = expect('/', line)?;
    let (dig, line) = parse_num(line)?;
    Ok((Button::Div(dig), line))
}
fn parse_unop(line: &str) -> Parser<'_, Button> {
    try_all(vec![parse_mul, parse_div], line)
}

fn parse_oct(line: &str) -> Parser<'_, Button> {
    let (_, line) = expect('o', line)?;
    let (_, line) = expect('c', line)?;
    let (_, line) = expect('t', line)?;
    Ok((Button::Octal, line))
}
fn parse_bksp(line: &str) -> Parser<'_, Button> {
    let (_, line) = expect('b', line)?;
    let (_, line) = expect('k', line)?;
    let (_, line) = expect('s', line)?;
    let (_, line) = expect('p', line)?;
    Ok((Button::Bksp, line))
}

fn parse_numbtn(line: &str) -> Parser<'_, Button> {
    let (dig, line) = parse_num(line)?;
    Ok((Button::Append(dig), line))
}
fn parse_noop(line: &str) -> Parser<'_, Button> {
    try_all(vec![parse_oct, parse_bksp, parse_numbtn], line)
}

fn parse_binop(line: &str) -> Parser<'_, Button> {
    let (v1, line) = parse_num(line)?;
    let (_, line) = expect('-', line)?;
    let (_, line) = expect('>', line)?;
    let (v2, line) = parse_num(line)?;
    Ok((Button::Replace(v1, v2), line))
}

fn parse_op(line: &str) -> Parser<'_, Button> {
    let (_, line) = expect('[', line)?;
    let (btn, line) = try_all(vec![parse_binop, parse_unop, parse_noop], line)?;
    let (_, line) = expect(']', line)?;
    Ok((btn, line))
}

fn try_all<A>(ps: Vec<ParserFn<A>>, line: &str) -> Parser<'_, A> {
    let mut errs: Vec<ParseErr> = Vec::new();
    for p in ps {
        match p(line) {
            Ok(v) => return Ok(v),
            Err(err) => {
                errs.push(err);
            }
        }
    }
    Err(ParseErr::UnexpectedErr("Not implemented"))
}

fn expect(c: char, line: &str) -> Parser<'_, char> {
    match line.chars().next() {
        None => Err(ParseErr::UnexpectedEOF("char")),
        Some(c_) if c == c_ => Ok((c, &line[1..])),
        Some(c_) => Err(ParseErr::UnexpectedChar(c, c_)),
    }
}

fn parse<A>(parser: ParserFn<A>, line: &str) -> Result<A, ParseErr> {
    let (a, _) = parser(line)?;
    Ok(a)
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        match parse(parse_op, value) {
            Ok(v) => v,
            Err(err) => panic!("'{value}' resulted in {:#?}", err),
        }
    }
}

struct State {
    buttons: Vec<Button>,
    display: Number,
}
fn main() {
    let inp = utils::load_input("day5");
    println!("Part 1: {}", p1(&inp));
    println!("Part 2: {}", p2(&inp));
}
fn p1(inp: &str) -> impl Display {
    let btns: Vec<Button> = inp
        .trim()
        .split(" ")
        .map(|c| c.into())
        .collect();
    println!("{:#?}", btns);
    0
}
fn p2(inp: &str) -> impl Display {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc() {
        assert_eq!(Ok(Button::Octal), parse(parse_op, "[oct]"));
        assert_eq!(Ok(Button::Bksp), parse(parse_op, "[bksp]"));
        assert_eq!(Ok(Button::Mul(2)), parse(parse_op, "[*2]"));
        assert_eq!(Ok(Button::Div(2)), parse(parse_op, "[/2]"));
        assert_eq!(Ok(Button::Replace(2, 4)), parse(parse_op, "[2->4]"));
        assert_eq!(Ok(Button::Append(2)), parse(parse_op, "[2]"));
    }
}
