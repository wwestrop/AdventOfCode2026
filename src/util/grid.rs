use std::fmt::{Debug, Display, Formatter, Write};
use std::ops::Index;
use crate::util::Point;

pub struct Grid {
    grid: Vec<Vec<char>>,
}

impl Grid {
    pub fn parse(input: &str) -> Grid {
        let grid = input.lines()
            .filter(|s| !s.is_empty())
            .map(|l| l.chars().collect())
            .collect();

        return Grid { grid };
    }

    pub fn is_in_range(&self, point: &Point) -> bool {
        return point.x() >= 0 && point.x() < self.columns() as i32
            && point.y() >= 0 && point.y() < self.rows() as i32;
    }

    pub fn columns(&self) -> usize {
        return self.grid[0].len();
    }

    pub fn rows(&self) -> usize {
        return self.grid.len();
    }
}

impl Index<&Point> for Grid {
    type Output = char;

    fn index(&self, index: &Point) -> &char {
        return &self.grid[index.y() as usize][index.x() as usize];
    }
}

fn print_grid(selff: &Grid, f: &mut Formatter<'_>) -> std::fmt::Result {
    for y in 0..selff.rows() {
        for x in 0..selff.columns() {
            f.write_char(selff.grid[y][x]);
        }
        f.write_char('\n');
    }

    return f.write_char('\n');
}

impl Debug for Grid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        return print_grid(&self, f);
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        return print_grid(&self, f);
    }
}