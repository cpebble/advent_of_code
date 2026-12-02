use std::collections::HashMap;
use std::fmt::Display;
use utils;

#[derive(Eq, PartialEq, Debug, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Not a color"),
        }
    }
}
impl From<usize> for Color {
    fn from(value: usize) -> Self {
        match value {
            1 => Color::Red,
            2 => Color::Orange,
            3 => Color::Yellow,
            4 => Color::Green,
            5 => Color::Blue,
            6 => Color::Violet,
            _ => panic!("Not a color"),
        }
    }
}
impl Color {
    fn value(&self) -> usize {
        match self {
            Color::Red => 1,
            Color::Orange => 2,
            Color::Yellow => 3,
            Color::Green => 4,
            Color::Blue => 5,
            Color::Violet => 6,
        }
    }
    fn d(&self, other: &Color) -> usize {
        let v1 = self.value();
        let v2 = other.value();
        if v1 < v2 { v2 - v1 } else { (v2 + 6) - v1 }
    }
}

fn main() {
    let inp = utils::load_input("day2");
    println!("Part 1: {}", p1(&inp));
    println!("Part 2: {}", p2(&inp));
}
fn p1(inp: &str) -> impl Display {
    inp.trim()
        .chars()
        .map(Color::from)
        .fold((0, Color::Red), |(acc, other), c| (acc + other.d(&c), c))
        .0
}
fn p2(inp: &str) -> impl Display {
    let program = inp.trim().chars();
    let mut counts: HashMap<char, usize> = HashMap::new();
    for col in program {
        *counts.entry(col).or_insert(0) += 1;
    }
    let mut prog = String::new();
    //for c in "roygbv".chars() {
    for c in "rvbgyo".chars() {
        if !counts.contains_key(&c) {continue}
        for _ in 0..counts[&c] {
            prog.push(c);
        }
    }
    prog.trim()
        .chars()
        .map(Color::from)
        .fold((0, Color::Red), |(acc, other), c| (acc + other.d(&c), c))
        .0
}
