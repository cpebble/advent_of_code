use utils;
use utils::color::Color;
use std::fmt::Display;


fn main() {
    let inp = utils::load_input("day4");
    println!("Part 1: {}", p1(&inp));
    println!("Part 2: {}", p2(&inp));
}

type MColor = Option<Color>;
fn from_ch(value: char) -> MColor {
    Color::try_from(value).ok()
}

fn eq(a: &MColor, b: &MColor) -> bool{
    match (a,b) {
        (None, _) | (_, None) => true,
        (Some(ac), Some(bc) ) if (a == b) => true,
        _ => false

    }
}

fn fill_none(a: &MColor) -> Color {
    match a {
        Some(c) => *c,
        None => Color::Red
    }
}

fn eval_pattern(pattern: &[Color], code: &[MColor]) -> bool {
    let pl = pattern.len();
    code.iter().enumerate().all(|(i, c)| 
        eq(c, &Some(pattern[i % pl]))
    )
}

fn calc_pattern(code: &[MColor], length: usize) -> Option<Vec<Color>> {
    let mut pat: Vec<MColor> = vec![None; length];
    for i in 0..code.len() {
        let c = &pat[i % length];
        let d = &code[i];
        match (c, d) {
            // Fail
            (Some(a), Some(b)) if a != b => return None,
            // Success
            (None, None) => continue,
            (Some(_), None) => continue,
            (Some(_), Some(_)) => continue,
            // Modify
            (None, Some(c)) => {
                pat[i%length] = Some(*c)
            },
        }
    }
    Some(pat.iter().map(fill_none).collect())

    
}

fn p1(inp: &str) -> impl Display {
    inp.lines().map(|l| {
        let code: Vec<MColor> = l.trim().chars().map(from_ch).collect();
        for i in 1..=code.len() {
            match calc_pattern(&code, i) {
                Some(_) => return i,
                None => continue
            }
        }
        panic!("No valid pattern(logic err) for: {:#?}", code)
    }).sum::<usize>()
}
fn p2(inp: &str) -> impl Display {
    let code: Vec<MColor> = inp.replace("\n", "").trim().chars().map(from_ch).collect();
    for i in 1..=code.len() {
        match calc_pattern(&code, i) {
            Some(_) => return i,
            None => continue
        }
    }
    panic!("No valid pattern(logic err) for: {:#?}", code)
    
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testCalc() {
        let x: Vec<MColor> = "rgbrgbrgb".chars().map(from_ch).collect();
        calc_pattern(&x, 3).unwrap();
    }
    #[test]
    fn testCalc2() {
        let x: Vec<MColor> = "??bg?v??".chars().map(from_ch).collect();
        calc_pattern(&x, 4).unwrap();
    }
}
