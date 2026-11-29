use std::fmt::{Display, Write};

use petgraph::{
    algo::{astar, dijkstra},
    graphmap::UnGraphMap,
};

advent_of_code::solution!(13);

#[derive(Debug, Clone)]
pub struct Maze {
    pub num_rows: usize,
    pub num_cols: usize,
    grid: Vec<char>,
}

impl Maze {
    fn is_open(&self, x: usize, y: usize) -> bool {
        x < self.num_cols && y < self.num_rows && self.grid[y * self.num_cols + x] == '.'
    }
    pub fn to_graph(&self) -> UnGraphMap<(usize, usize), ()> {
        let mut g = UnGraphMap::new();
        for y in 0..self.num_rows {
            for x in 0..self.num_cols {
                if !self.is_open(x, y) {
                    continue;
                }
                g.add_node((x, y));
                // Undirected, so only link right and down; left/up are covered
                // when we visit the neighbour.
                if self.is_open(x + 1, y) {
                    g.add_edge((x, y), (x + 1, y), ());
                }
                if self.is_open(x, y + 1) {
                    g.add_edge((x, y), (x, y + 1), ());
                }
            }
        }
        g
    }
}

impl Display for Maze {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for r in 0..self.num_rows {
            for c in 0..self.num_cols {
                f.write_char(*self.grid.get(r * self.num_cols + c).unwrap())?;
            }
            f.write_str("\n")?;
        }
        Ok(())
    }
}

/// build a SxS maze using the provided fn to determine if it's a wall or space
pub fn build_maze(
    fav: usize,
    rows: usize,
    cols: usize,
    f: impl Fn(usize, usize, usize) -> char,
) -> Maze {
    let mut maze = vec![];
    for y in 0..rows {
        for x in 0..cols {
            maze.push(f(fav, x, y));
        }
    }
    Maze {
        num_rows: rows,
        num_cols: cols,
        grid: maze,
    }
}

fn is_open_or_wall(fav: usize, x: usize, y: usize) -> char {
    let sum = ((x * x) + (3 * x) + (2 * x * y) + y + (y * y)) + fav;
    if sum.count_ones().is_multiple_of(2) {
        '.'
    } else {
        '#'
    }
}

pub fn shortest_path(fav: usize, start: (usize, usize), goal: (usize, usize)) -> Option<u64> {
    let margin = 10; // maze is unbounded, technically...

    let maze = build_maze(fav, goal.1 + margin, goal.0 + margin, is_open_or_wall);

    // println!("{maze}");

    let graph = maze.to_graph();

    astar(
        &graph,
        start,
        |node| node == goal,
        |_| 1,
        |(x, y)| x.abs_diff(goal.0) + y.abs_diff(goal.1), // manhattan
    )
    .map(|result| result.0 as u64)
}

pub fn reachable_within(fav: usize, start: (usize, usize), steps: usize) -> Option<u64> {
    let margin = 20; // maze is unbounded, technically...

    let maze = build_maze(fav, steps + margin, steps + margin, is_open_or_wall);

    let graph = maze.to_graph();

    Some(
        dijkstra(&graph, start, None, |_| 1)
            .values()
            .filter(|dist| **dist <= steps)
            .count() as u64,
    )
}

pub fn part_one(_input: &str) -> Option<u64> {
    let fav = 1352;
    let start = (1, 1);
    let goal = (31, 39);
    shortest_path(fav, start, goal)
}

pub fn part_two(_input: &str) -> Option<u64> {
    reachable_within(1352, (1, 1), 50)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = shortest_path(10, (1, 1), (7, 4));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
