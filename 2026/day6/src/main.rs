use regex::{Regex, regex};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    fmt::Display,
};
use utils;

fn main() {
    let inp = utils::load_input("day6");
    println!("Part 1: {}", p1(&inp));
    println!("Part 2: {}", p2(&inp));
}

type State = HashMap<usize, Vec<usize>>;

fn init() -> State {
    HashMap::new()
}

fn dijks(m: &HashMap<usize, Vec<usize>>, start_id: usize) -> HashMap<usize, usize> {
    let mut queue = BinaryHeap::new();
    let mut distances: HashMap<usize, usize> = HashMap::new();
    queue.push(Reverse((0usize, start_id)));
    while let Some(Reverse((d, id))) = queue.pop() {
        if distances.contains_key(&id) {
            continue;
        }
        distances.insert(id, d);
        let neighbors = m.get(&id).unwrap();
        for n in neighbors {
            if distances.contains_key(n) {
                continue;
            }
            queue.push(Reverse((d + 1, *n)));
        }
    }
    distances
}

fn p1(inp: &str) -> impl Display {
    let mut m = init();
    let mut in_ranks: HashMap<usize, usize> = HashMap::new();
    for (_, [num, nums]) in regex!(r"(\d*)-([\d,]*)")
        .captures_iter(inp)
        .map(|c| c.extract())
    {
        let from = num.parse::<usize>().unwrap();
        let tos: Vec<usize> = nums
            .split(",")
            .map(|n| n.parse::<usize>().unwrap())
            .collect();
        for to in tos {
            m.entry(from).or_default().push(to);
            m.entry(to).or_default().push(from);
            *in_ranks.entry(from).or_default() += 1;
            *in_ranks.entry(to).or_default() += 1;
        }
    }
    // We now have a set of corners, in_ranks = 2
    let corners: Vec<usize> = in_ranks
        .into_iter()
        .filter(|(k, v)| *v == 2)
        .map(|v| v.0)
        .collect();
    // DFS from corners
    let corner_dists: Vec<HashMap<usize, usize>> =
        corners.iter().map(|id| dijks(&m, *id)).collect();
    let opt_dist = usize::min(corner_dists[0][&corners[1]], corner_dists[0][&corners[2]]);
    let result: Vec<usize> = m
        .into_keys()
        .filter(|id| corner_dists[0].get(id).unwrap() == &opt_dist)
        .filter(|id| corner_dists[1].get(id).unwrap() == &opt_dist)
        .filter(|id| corner_dists[2].get(id).unwrap() == &opt_dist)
        .filter(|id| corner_dists[3].get(id).unwrap() == &opt_dist)
        .collect();
    result[0]
}
fn p2(inp: &str) -> impl Display {
    let mut m = init();
    let mut in_ranks: HashMap<usize, usize> = HashMap::new();
    for (_, [num, nums]) in regex!(r"(\d*)-([\d,]*)")
        .captures_iter(inp)
        .map(|c| c.extract())
    {
        let from = num.parse::<usize>().unwrap();
        let tos: Vec<usize> = nums
            .split(",")
            .map(|n| n.parse::<usize>().unwrap())
            .collect();
        for to in tos {
            m.entry(from).or_default().push(to);
            m.entry(to).or_default().push(from);
            *in_ranks.entry(from).or_default() += 1;
            *in_ranks.entry(to).or_default() += 1;
        }
    }
    // We now have a set of corners, in_ranks = 2
    let corners: Vec<usize> = in_ranks
        .into_iter()
        .filter(|(k, v)| *v == 2)
        .map(|v| v.0)
        .collect();
    // DFS from corners
    let corner_dists: Vec<HashMap<usize, usize>> =
        corners.iter().map(|id| dijks(&m, *id)).collect();
    let topl = 0usize;
    let topr = if corner_dists[0][&corners[1]] > corner_dists[0][&corners[2]] {
        2usize;
    } else {
        1usize;
    };

    0
}
