use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
};
use utils;

fn main() {
    let inp = utils::load_input(true, "day20");
    println!("Part 1: {}", p1(&inp));
    println!("Part 2: {}", p2(&inp));
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum MTyp {
    BroadCast,
    FlipFlop,
    Conjunction,
    Output,
}
impl Display for MTyp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MTyp::BroadCast => write!(f, ""),
            MTyp::FlipFlop => write!(f, "%"),
            MTyp::Conjunction => write!(f, "&"),
            MTyp::Output => write!(f, ">"),
        }
    }
}

#[derive(Debug, Clone)]
enum MState {
    BC,
    FF(bool),
    CJ(HashMap<u64, bool>),
}

#[derive(Debug)]
struct System {
    nodes: Vec<(u64, MTyp)>,
    edges: Vec<(u64, u64)>,
    names: Vec<(u64, String)>,
}

impl System {
    fn children(&self, v: &u64) -> Vec<u64> {
        self.edges
            .iter()
            .filter_map(|(a, b)| if a == v { Some(*b) } else { None })
            .collect()
    }
    fn parents(&self, v: &u64) -> Vec<u64> {
        self.edges
            .iter()
            .filter_map(|(a, b)| if b == v { Some(*a) } else { None })
            .collect()
    }
    fn get_type(&self, v: &u64) -> MTyp {
        match utils::lookup(&self.nodes, v) {
            Some(typ) => *typ,
            None => {
                //println!("Tried to get type of unexisting node {}", v);
                MTyp::Output

            },
        }
    }
    fn pulse(&self, pulse: Pulse, state: State) -> (State, Vec<Pulse>) {
        let (pid, sig, cid) = pulse;
        let mut new_state = state.clone();
        match self.get_type(&cid) {
            MTyp::BroadCast => (new_state, self.send(cid, sig)),
            MTyp::FlipFlop => {
                // Nothing happens when it receives high
                if sig {
                    (new_state, Vec::new())
                }
                // If low, flip then send new signal
                else {
                    let MState::FF(cur_ff) = new_state.get(&cid).unwrap() else {
                        panic!("FlipFlop was not a flipflop")
                    };
                    let new_ff = !(*cur_ff);
                    new_state.insert(cid, MState::FF(new_ff));
                    (new_state, self.send(cid, new_ff))
                }
            }
            MTyp::Conjunction => {
                // Kinda sloppy but
                // 1. Loads the old state
                // 2. Updates state(parent_id) = received signal
                // 3. records whether all are high(has to be done before value is handed off)
                // 4. inserts new module state in big state
                let MState::CJ(cur_cj) = new_state.get(&cid).unwrap() else {
                    panic!("CJ was not a CJ")
                };
                let mut ccj = cur_cj.clone();
                ccj.insert(pid, sig);
                let p = ccj.values().all(|sig| *sig);
                new_state.insert(cid, MState::CJ(ccj));
                (new_state, self.send(cid, !p))
            }
            MTyp::Output => {
                //println!("{} sent to output", sig);
                (new_state, [].into())
            }
        }
    }

    fn send(&self, sender: u64, pulse: bool) -> Vec<Pulse> {
        self.children(&sender)
            .iter()
            .map(|cid| (sender, pulse, *cid))
            .collect()
    }
    fn name(&self, mid: &u64) -> &str {
        match utils::lookup(&self.names, mid) {
            Some(name) => name,
            None => "Unknown",
        }
        // utils::lookup(&self.names, mid).expect(&format!("Node with id {} doesn't exist", mid))
    }
    fn format(&self) -> String {
        String::from("System: \n")
            + &self
                .nodes
                .iter()
                .map(|(mid, mtyp)| {
                    format!(
                        "{}{} -> {}",
                        mtyp,
                        self.name(mid),
                        self.children(mid)
                            .iter()
                            .map(|cid| self.name(cid))
                            .collect::<Vec<&str>>()
                            .join(", ")
                    )
                })
                .collect::<Vec<String>>()
                .join("\n")
    }
    /// Send low to "broadcaster" then continue until system is at rest
    /// Returns (new state, highs, lows)
    fn push_button(&self, initial_state: &State) -> (State, usize, usize) {
        let mut highs = 0;
        let mut lows = 0;
        // Init work queue
        let mut queue: VecDeque<Pulse> = VecDeque::new();
        queue.push_front((0, false, utils::name_to_id("broadcaster")));
        // get a mutable state
        let mut state = initial_state.clone();
        while queue.len() > 0 {
            // Signal to parse
            let signal = queue.pop_front().unwrap();
            // update counts
            if signal.1 {
                highs += 1;
            } else {
                lows += 1;
            }
            // Evaluate the system
            let (new_state, new_pulses) = self.pulse(signal, state);
            state = new_state;
            for pulse in new_pulses {
                // Tracing
                // println!( "{} --{}-> {}", self.name(&pulse.0), pulse.1, self.name(&pulse.2));
                queue.push_back(pulse);
            }
        }
        (state, highs, lows)
    }
    fn monkey_push(&self, initial_state: &State) -> usize {
        let target = utils::name_to_id("rx");
        let mut pushes = 0;
        let mut turned_on = false;
        let mut state = initial_state.clone();
        let mut queue: VecDeque<Pulse> = VecDeque::new();
        loop {
            if pushes % 1000 == 0 {
                println!("{}", pushes);
            }
            turned_on = false;
            pushes += 1;
            // Init work queue
            queue.push_front((0, false, utils::name_to_id("broadcaster")));
            // get a mutable state
            while queue.len() > 0 {
                // Signal to parse
                let signal = queue.pop_front().unwrap();
                // update counts
                if signal.2 == target{
                    if ! turned_on {
                        //println!("Target hit after {}", pushes);
                        turned_on = true;
                    }
                    if ! signal.1 {
                        return pushes;
                    }
                }
                // Evaluate the system
                let (new_state, new_pulses) = self.pulse(signal, state);
                state = new_state;
                for pulse in new_pulses {
                    // Tracing
                    // println!( "{} --{}-> {}", self.name(&pulse.0), pulse.1, self.name(&pulse.2));
                    queue.push_back(pulse);
                }
            }
        }
        
    }
}

impl Display for System {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.format())
    }
}

type State = HashMap<u64, MState>;
type Pulse = (u64, bool, u64);

impl From<&System> for State {
    fn from(system: &System) -> Self {
        State::from_iter(system.nodes.iter().map(|(mid, mtyp)| {
            (
                *mid,
                match mtyp {
                    MTyp::BroadCast => MState::BC,
                    MTyp::FlipFlop => MState::FF(false),
                    MTyp::Conjunction => MState::CJ(
                        system
                            .parents(mid)
                            .iter()
                            .map(|pid| (*pid, false))
                            .collect(),
                    ),
                    MTyp::Output => MState::BC,
                },
            )
        }))
    }
}

fn parse_system(inp: &str) -> System {
    let mut system = System {
        nodes: Vec::new(),
        edges: Vec::new(),
        names: Vec::new(),
    };

    for line in inp.lines() {
        let mut lrsplit = line.split(" -> ");
        let name = lrsplit.next().expect(&format!("Invalid line {line}"));
        let children = lrsplit.next().expect(&format!("Invalid line {line}"));

        if name == "output" {
            system
                .nodes
                .push((utils::name_to_id("output"), MTyp::Output));
            system
                .names
                .push((utils::name_to_id("output"), "Output".into()));
            continue;
        }
        // Parse name
        let (mname, mtyp) = match utils::head_tail_panic(name.chars()) {
            ('%', rest) => (String::from_iter(rest), MTyp::FlipFlop),
            ('&', rest) => (String::from_iter(rest), MTyp::Conjunction),
            _ => (String::from(name), MTyp::BroadCast),
        };
        let mid = utils::name_to_id(&mname);
        // parse children
        let mut edges: Vec<(u64, u64)> = children
            .split(',')
            .map(str::trim)
            .map(|child| (mid, utils::name_to_id(child)))
            .collect();

        system.nodes.push((mid, mtyp));
        system.names.push((mid, mname));
        system.edges.append(&mut edges);
    }

    system
}


fn p1(inp: &str) -> usize {
    let system = parse_system(inp);

    println!("{}\n\n", system);
    let mut state = State::from(&system);
    let mut highs = 0;
    let mut lows = 0;
    for i in 0..1000 {
        let res = system.push_button(&state);
        highs += res.1;
        lows += res.2;
        state = res.0;
    }

    return highs * lows;
}
fn p2(inp: &str) -> usize {
    let system = parse_system(inp);

    println!("{}\n\n", system);
    let state = State::from(&system);
    return system.monkey_push(&state);
}

#[cfg(test)]
mod tests {
    use crate::*;
    use utils::name_to_id as nid;

    #[test]
    pub fn basic_parsing() -> () {
        let test_sys = "
broadcaster -> a, b, c
%a -> b
%b -> c
%c -> inv
&inv -> a"
            .trim();
        let system = parse_system(test_sys);
        println!("{:?}", system);
        assert_eq!(
            system.children(&nid("broadcaster")),
            vec![nid("a"), nid("b"), nid("c")]
        );
    }
    #[test]
    pub fn basic_system() -> () {
        let test_sys = "
broadcaster -> a, b, c
%a -> b
%b -> c
%c -> inv
&inv -> a"
            .trim();
        let system = parse_system(test_sys);
        let state = State::from(&system);
        let (new_state, pulses) = system.pulse((0, true, nid("broadcaster")), state);
        assert_eq!(pulses[0], (nid("broadcaster"), true, nid("a")));
        assert_eq!(pulses[1], (nid("broadcaster"), true, nid("b")));
        assert_eq!(pulses[2], (nid("broadcaster"), true, nid("c")));
    }
}
