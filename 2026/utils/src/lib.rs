use regex::Regex;
use std::env;
use std::error::Error;
use std::fmt::Display;
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, stdin};
use std::path::Path;

pub mod color;

fn find_file(day: &str) -> String {
    let prod = match env::var("AOC_PROD") {
        Ok(v) if v == "0" => false,
        Ok(v) if v == "false" => false,
        Ok(_) => true,
        Err(_) => false,
    };
    let fixed_fpath = match prod {
        true => format!("inputs/{}.input", day),
        false => format!("inputs/{}.example", day),
    };
    let fpath = env::var("AOC_IN").unwrap_or(fixed_fpath);

    let mut in_buffer = String::new();
    if fpath == "stdin" {
        stdin()
            .read_to_string(&mut in_buffer)
            .expect("Couldn't read stdin");
    } else {
        match File::open(Path::new(&fpath)) {
            Ok(mut f) => f
                .read_to_string(&mut in_buffer)
                .expect("Couldn't read stdin"),
            Err(e) => panic!("File {} err {}", fpath, e),
        };
    }
    in_buffer
}

pub fn load_input(day: &str) -> String {
    let file = find_file(day);
    file
}

#[derive(Eq, PartialEq, Hash, Debug)]
pub struct IMaze<A> {
    pub height: usize,
    pub width: usize,
    pub maze: Vec<Vec<A>>,
}

pub type Maze = IMaze<u8>;
pub type TMaze = IMaze<Tile>;

impl From<IMaze<u8>> for IMaze<Tile> {
    fn from(value: IMaze<u8>) -> Self {
        let mut m = Vec::new();

        for r in 0..value.height {
            let mut rv = Vec::new();
            for c in 0..value.width {
                rv.push((value.maze[r][c] as char).into());
            }
            m.push(rv)
        }
        IMaze {
            height: value.height,
            width: value.width,
            maze: m,
        }
    }
}

impl<A> IMaze<A> {
    pub fn generate<F>(height: usize, width: usize, f: F) -> IMaze<A>
    where
        F: Fn(usize, usize) -> A,
    {
        let mut arr: Vec<Vec<A>> = Vec::new();
        for r in 0..height {
            let mut row = Vec::new();
            for c in 0..width {
                row.push(f(r, c));
            }
            arr.push(row);
        }
        IMaze {
            height,
            width,
            maze: arr,
        }
    }
    pub fn n_edge(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.width).map(|c| (0, c))
    }
    pub fn s_edge(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.width).map(|c| (self.height - 1, c))
    }
    pub fn w_edge(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.height).map(|r| (r, 0))
    }
    pub fn e_edge(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.height).map(|r| (r, self.width - 1))
    }
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.n_edge()
            .chain(self.s_edge())
            .chain(self.w_edge())
            .chain(self.e_edge())
    }
}
impl<A: Copy> IMaze<A> {
    pub fn neighbors(&self, r: usize, c: usize) -> Vec<(A, usize, usize)> {
        let w = self.width as isize;
        let h = self.height as isize;
        let mut neigbors: Vec<(A, usize, usize)> = Vec::new();
        for (dy, dx) in I_GRID_DIRECTIONS.iter() {
            let (nr, nc) = ((r as isize) + *dy, (c as isize) + *dx);
            if 0 <= nr && nr < h && 0 <= nc && nc < w {
                neigbors.push((
                    self.maze[nr as usize][nc as usize],
                    nr.try_into().unwrap(),
                    nc.try_into().unwrap(),
                ));
            }
        }
        return neigbors;
    }
}

impl IMaze<u8> {
    pub fn to_str(&self) -> String {
        let mut out = String::new();
        for r in 0..self.height {
            for c in 0..self.width {
                out.push(self.maze[r][c].clone() as char);
            }
            out.push('\n');
        }
        out
    }
}
impl IMaze<Tile> {
    pub fn to_str(&self) -> String {
        let mut out = String::new();
        for r in 0..self.height {
            for c in 0..self.width {
                out.push(self.maze[r][c].clone().into());
            }
            out.push('\n');
        }
        out
    }
}
impl<A: Clone> Clone for IMaze<A> {
    fn clone(&self) -> Self {
        Self {
            height: self.height.clone(),
            width: self.width.clone(),
            maze: self.maze.clone(),
        }
    }
}

pub struct MazeIter<'a, A> {
    maze: &'a IMaze<A>,
    r: usize,
    c: usize,
    started: bool,
}
impl<'a, A> MazeIter<'a, A> {
    pub fn new(m: &'a IMaze<A>) -> MazeIter<'a, A> {
        MazeIter {
            maze: m,
            r: 0,
            c: 0,
            started: false,
        }
    }
}
impl<'a, A: Copy> Iterator for MazeIter<'a, A> {
    type Item = (usize, usize, A);

    fn next(&mut self) -> Option<Self::Item> {
        if !self.started {
            self.started = true;
            return Some((self.r, self.c, self.maze.maze[self.r][self.c]));
        }
        self.c += 1;
        if self.c == self.maze.width {
            self.c = 0;
            self.r += 1;
        }
        if self.r == self.maze.height {
            None
        } else {
            Some((self.r, self.c, self.maze.maze[self.r][self.c]))
        }
    }
}

impl<'a, A: Copy> IntoIterator for &'a IMaze<A> {
    type Item = (usize, usize, A);

    type IntoIter = MazeIter<'a, A>;

    fn into_iter(self) -> Self::IntoIter {
        MazeIter::new(&self)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Tile {
    Hash,
    Dot,
    QMark,
    Round,
    FSlash,
    BSlash,
    Dash,
    Pipe,
}
impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Tile::Hash,
            '.' => Tile::Dot,
            '?' => Tile::QMark,
            'O' => Tile::Round,
            '/' => Tile::FSlash,
            '\\' => Tile::BSlash,
            '-' => Tile::Dash,
            '|' => Tile::Pipe,
            c => panic!("Unknown tile '{c}'"),
        }
    }
}

impl From<Tile> for char {
    fn from(val: Tile) -> Self {
        match val {
            Tile::Hash => '#',
            Tile::Dot => '.',
            Tile::QMark => '?',
            Tile::Round => 'O',
            Tile::FSlash => '/',
            Tile::BSlash => '\\',
            Tile::Dash => '-',
            Tile::Pipe => '|',
        }
    }
}
impl From<&Tile> for char {
    fn from(val: &Tile) -> Self {
        match val {
            Tile::Hash => '#',
            Tile::Dot => '.',
            Tile::QMark => '?',
            Tile::Round => 'O',
            Tile::FSlash => '/',
            Tile::BSlash => '\\',
            Tile::Dash => '-',
            Tile::Pipe => '|',
        }
    }
}
impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c: char = self.into();
        return write!(f, "{}", c);
    }
}

pub fn load_parts(inp: &str) -> Vec<&str> {
    inp.split("\n\n").collect()
}

pub fn parse_numbers(inp: &str) -> Vec<isize> {
    let numregex = Regex::new(r"(-?\d+)").unwrap();
    numregex
        .captures_iter(inp)
        .map(|c| {
            let (_, [num]) = c.extract();
            num
        })
        .map(|c| {
            c.parse::<isize>()
                .expect(&format!("Couldn't parse '{}' as isize", c))
        })
        .collect()
}

/// Returns: Height, width, vecvec
pub fn load_2darr(inp: &str) -> Maze {
    let height: usize = inp.lines().count();
    let width: usize = inp.lines().next().unwrap().len();
    let mut arr: Vec<Vec<u8>> = Vec::new();
    for l in inp.lines() {
        arr.push(Vec::from(l));
    }
    Maze {
        height,
        width,
        maze: arr,
    }
}
pub fn load_2d_tile_arr(inp: &str) -> TMaze {
    let height: usize = inp.lines().count();
    let width: usize = inp.lines().next().unwrap().len();
    let mut arr: Vec<Vec<Tile>> = Vec::new();
    for l in inp.lines() {
        arr.push(l.chars().map(Tile::from).collect())
    }
    TMaze {
        height,
        width,
        maze: arr,
    }
}
pub const COMPASS_DIRECTIONS: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
pub const GRID_DIRECTIONS: [(i32, i32); 8] = [
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
];
pub const I_GRID_DIRECTIONS: [(isize, isize); 8] = [
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
];
pub fn neighbors_2d(r: usize, c: usize, maze: &Maze) -> Vec<(u8, i32, i32)> {
    let w = maze.width as i32;
    let h = maze.height as i32;
    let mut neigbors: Vec<(u8, i32, i32)> = Vec::new();
    for (dy, dx) in GRID_DIRECTIONS.iter() {
        let (nr, nc) = ((r as i32) + dy, (c as i32) + dx);
        if 0 <= nr && nr < h && 0 <= nc && nc < w {
            neigbors.push((maze.maze[nr as usize][nc as usize], nr, nc));
        }
    }
    return neigbors;
}

pub fn manhattan_distance(a: (usize, usize), b: (usize, usize)) -> usize {
    let (ar, ac) = a;
    let (br, bc) = b;
    let dr = if ar > br { ar - br } else { br - ar };
    let dc = if ac > bc { ac - bc } else { bc - ac };
    dr + dc
}

pub fn strvec<A>(arr: &Vec<A>, sep: &str) -> String
where
    A: Display,
{
    let mut s = String::new();
    for i in 0..arr.len() {
        s.push_str(arr[i].to_string().as_str());
        if i != arr.len() - 1 {
            s.push_str(sep)
        }
    }
    return s;
}

pub fn determinant_2x2(a: isize, b: isize, c: isize, d: isize) -> isize {
    (a * d) - (b * c)
}

// impl Iterator<Item = (usize, usize)> + '_ {
pub fn head_tail<A>(mut obj: impl Iterator<Item = A>) -> Option<(A, Option<Vec<A>>)> {
    match obj.next() {
        None => None,
        Some(el) => {
            let rest: Vec<A> = obj.collect();
            if rest.len() == 0 {
                Some((el, None))
            } else {
                Some((el, Some(rest)))
            }
        }
    }
}
pub fn head_tail_panic<A>(obj: impl Iterator<Item = A>) -> (A, Vec<A>) {
    match head_tail(obj) {
        None => panic!("List was empty"),
        Some((_, None)) => panic!("List had only head"),
        Some((h, Some(t))) => (h, t),
    }
}

// Hashes a string
// Used to avoid string copying when names are used often
// and I want to avoid all the string copying
pub fn name_to_id(nm: &str) -> u64 {
    let mut s = DefaultHasher::new();
    nm.hash(&mut s);
    s.finish()
}

pub fn lookup<'a, A: Eq, B>(table: &'a Vec<(A, B)>, query: &A) -> Option<&'a B> {
    for (k, v) in table {
        if k == query {
            return Some(v);
        }
    }
    return None;
}

#[cfg(test)]
mod tests {

    #[test]
    fn it_works() {
        assert_eq!(4, 4);
    }
}
