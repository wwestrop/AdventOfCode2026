use std::fmt::{Display, Formatter};
use std::ops::Add;

#[derive(Clone)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn origin() -> Self {
        return Point { x: 0, y: 0 };
    }

    pub fn parse(str: &str) -> Point {
        let parts: Vec<&str> = str.split(",").collect();
        
        let x: i32 = str::parse(parts[0]).unwrap();
        let y: i32 = str::parse(parts[1]).unwrap();
        
        return Point::new(x, y);
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let x = self.x;
        let y = self.y;
        write!(f, "{x},{y}")?;
        return Ok(());
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, rhs: Point) -> Point {
        return Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Add<&Point> for Point {
    type Output = Point;

    fn add(self, rhs: &Point) -> Point {
        return Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}