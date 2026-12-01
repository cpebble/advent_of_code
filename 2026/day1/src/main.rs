use std::collections::HashMap;
use std::fmt::Display;
use utils;

fn main() {
    let inp = utils::load_input("day1");
    println!("Part 1: {}", p1(&inp));
    println!("Part 2: {}", p2(&inp));
}
fn p1(inp: &str) -> impl Display {
    // Parse
    let ids = utils::parse_numbers(inp);
    // Collect and count
    let mut most_common: HashMap<isize, usize> = HashMap::new();
    for id in ids {
        *most_common.entry(id).or_insert(0) += 1;
    }
    // Sort
    let mut mc_sorted: Vec<(isize, usize)> = most_common.into_iter().collect();
    mc_sorted.sort_by_key(|(k1, v1)| *v1);
    mc_sorted.reverse();
    // Return
    mc_sorted[0].0 * mc_sorted[1].0 * mc_sorted[2].0
}
fn p2(inp: &str) -> impl Display {
    // Parse
    let ids = utils::parse_numbers(inp);
    // Collect and count
    let mut most_common: HashMap<isize, usize> = HashMap::new();
    for id in ids {
        *most_common.entry(id).or_insert(0) += 1;
    }
    // Sort
    let mut mc_sorted: Vec<(isize, usize)> = most_common.into_iter().collect();
    mc_sorted.sort_by_key(|(k1, v1)| *v1);
    // Return
    mc_sorted[0].0 * mc_sorted[1].0 * mc_sorted[2].0
}
