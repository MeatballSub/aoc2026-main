use std::{fmt, ops::Add};

#[derive(PartialEq, Eq, Hash, Debug, Copy, Clone)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

#[derive(PartialEq, Eq, Hash, Debug, Copy, Clone)]
pub struct Point3D {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub enum Dir {
    North,
    South,
    East,
    West,
    NorthEast,
    SouthEast,
    SouthWest,
    NorthWest,
}

pub static DIRS: [Dir; 4] = [Dir::North, Dir::South, Dir::East, Dir::West];

pub static ALL_DIRS: [Dir; 8] = [
    Dir::North,
    Dir::NorthEast,
    Dir::East,
    Dir::SouthEast,
    Dir::South,
    Dir::SouthWest,
    Dir::West,
    Dir::NorthWest,
];

pub fn turn_left(d: &Dir) -> Dir {
    match d {
        Dir::East => Dir::North,
        Dir::North => Dir::West,
        Dir::South => Dir::East,
        Dir::West => Dir::South,
        Dir::NorthEast => Dir::NorthWest,
        Dir::NorthWest => Dir::SouthWest,
        Dir::SouthWest => Dir::SouthEast,
        Dir::SouthEast => Dir::NorthEast,
    }
}

pub fn turn_right(d: &Dir) -> Dir {
    match d {
        Dir::East => Dir::South,
        Dir::North => Dir::East,
        Dir::South => Dir::West,
        Dir::West => Dir::North,
        Dir::NorthEast => Dir::SouthEast,
        Dir::SouthEast => Dir::SouthWest,
        Dir::SouthWest => Dir::NorthWest,
        Dir::NorthWest => Dir::NorthEast,
    }
}

pub fn move_n(p: &Point, d: &Dir, n: i64) -> Point {
    let x_offset = match d {
        Dir::East => n,
        Dir::NorthEast => n,
        Dir::SouthEast => n,
        Dir::West => -n,
        Dir::NorthWest => -n,
        Dir::SouthWest => -n,
        _ => 0,
    };
    let y_offset = match d {
        Dir::North => -n,
        Dir::NorthEast => -n,
        Dir::NorthWest => -n,
        Dir::South => n,
        Dir::SouthEast => n,
        Dir::SouthWest => n,
        _ => 0,
    };
    Point {
        x: p.x + x_offset,
        y: p.y + y_offset,
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "x: {}, y: {}", self.x, self.y)
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Point3D {
    pub fn line_dist(&self, other: &Self) -> f64 {
        let total = self.x.abs_diff(other.x).pow(2)
            + self.y.abs_diff(other.y).pow(2)
            + self.z.abs_diff(other.z).pow(2);
        (total as f64).sqrt()
    }
    pub fn grid_dist(&self, other: &Self) -> u64 {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y) + self.z.abs_diff(other.z)
    }
}
