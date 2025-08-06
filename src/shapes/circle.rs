use crate::shapes::area::Area;
use crate::shapes::collisions::{Contains, Points};
use std::f64::consts::PI;
use std::fmt::Display;
use std::str::FromStr;

pub struct Circle {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

impl Display for Circle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Circle({}, {}, {})", self.x, self.y, self.radius)
    }
}

impl Contains for Circle {
    fn contains_point(&self, (x, y): (f64, f64)) -> bool {
        let dx = self.x - x;
        let dy = self.y - y;
        return dx * dx + dy * dy <= self.radius * self.radius;
    }
}

impl Points for Circle {
    fn points(&self) -> super::collisions::PointIter {
        return vec![(self.x, self.y)].into();
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        return PI * self.radius * self.radius;
    }
}

impl FromStr for Circle {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts = s.split(" ").collect::<Vec<_>>();
        if parts.len() != 3 {
            return Err(anyhow::anyhow!("Invalid rectangle format from str"));
        }

        return Ok(Circle {
            x: parts[0].parse::<f64>()?,
            y: parts[1].parse::<f64>()?,
            radius: parts[2].parse::<f64>()?,
        });
    }
}
