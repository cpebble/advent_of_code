use std::fmt::Display;
use utils::{self, Maze, TMaze, Tile};

fn main() {
    let inp = utils::load_input("day3");
    println!("Part 1: {}", p1(&inp));
    println!("Part 2: {}", p2(&inp));
}

fn find_num_squares(m: &TMaze, r_start: usize, c_start: usize) -> usize {
    // Shortest length from r_start to num_rows and from c_start to num_cols
    let mut count: usize = 0;
    for i in 1..usize::min(m.height - r_start, m.width - c_start) {
        if m.maze[r_start][c_start + i] == Tile::Hash
            && m.maze[r_start + i][c_start] == Tile::Hash
            && m.maze[r_start + i][c_start + i] == Tile::Hash
        {
            count += 1;
        }
    }
    count
}
fn find_all_squares(m: &TMaze, r_start: isize, c_start: isize) -> usize {
    // Shortest length from r_start to num_rows and from c_start to num_cols
    let mut count: usize = 0;
    
    for r in (r_start as usize)..m.height {
        for c in ((c_start as usize) + 1)..m.width { // +1 here avoids finding the top-left of a square
                                                 // rotated 90*
            if r == 0 && c == 0 { continue }
            if m.maze[r][c] == Tile::Hash {
                let dr = (r as isize) - r_start;
                let dc = (c as isize) - c_start;
                let r4 = (r as isize) - dc;
                let c4 = (c as isize) + dr;
                let r3 = r_start - dc;
                let c3 = c_start + dr;
                if r3 >= (m.height as isize) || r3 < 0 || r4 >= (m.height as isize) || r4 < 0 || 
                   c3 >= (m.width as isize) || c3 < 0 || c4 >= (m.width as isize) || c4 < 0 { continue }
                if m.maze[r3 as usize][c3 as usize] == Tile::Hash && m.maze[r4 as usize][c4 as usize] == Tile::Hash {
                    count += 1;
                }
                // If this has found something, treat it as the top-right corner, calculate
                // ... (r1,c1)... ... (r2,c2)
                // ...
                // ...
                // ...
                // (r3,c3) ... ...(r4, c4) ...
                //
                // (dr, dc) = (r2 - r1, c2 - c1)
                // (r3, c3) = (-dc, dr)
                // r3 = -(c2 - c1)
                // c3 = (c2 - c1)
            }
                
        }
    }
    count
}

fn p1(inp: &str) -> impl Display {
    let map = utils::load_2d_tile_arr(inp);
    map.into_iter().map(|(r, c, t)| {
        if t == Tile::Hash {
            find_num_squares(&map, r, c)
        } else {
            0
        }
    }).sum::<usize>()
}
fn p2(inp: &str) -> impl Display {
    let map = utils::load_2d_tile_arr(inp);
    map.into_iter().map(|(r, c, t)| {
        if t == Tile::Hash {
            find_all_squares(&map, r as isize, c as isize)
        } else {
            0
        }
    }).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_num_test() {
        let mtest1 = utils::load_2d_tile_arr(
            "\
#..#
.##.
.##.
#..#",
        );
        let mtest2 = utils::load_2d_tile_arr(
            "\
.##..
.##.#
.....
#.##.
..##.",
        );
        assert_eq!(find_num_squares(&mtest1, 0, 0), 1);
        assert_eq!(find_num_squares(&mtest1, 1, 1), 1);
        assert_eq!(find_num_squares(&mtest2, 0, 1), 1);
        assert_eq!(find_num_squares(&mtest2, 3, 2), 1);
    }
}
