use std::{
  cmp::Ordering,
  collections::{HashMap, HashSet},
  ops::Add,
};

use aoc_util::{Solver, SolverOutput};

#[derive(Default)]
pub struct Day3;

impl Solver for Day3 {
  fn part_one(&self, input: &str) -> SolverOutput {
    let trees = parse_trees(input);
    let max_x = trees.iter().map(|e| e.x).max().unwrap();
    SolverOutput::Num(
      trees
        .iter()
        .flat_map(|&p| {
          (1..=(max_x - p.x)).map(move |dx| {
            let nx = p.x + dx;
            let ny = p.y + dx;
            (Point::new(nx, p.y), Point::new(p.x, ny), Point::new(nx, ny))
          })
        })
        .filter(|(one, two, three)| {
          trees.contains(one) && trees.contains(two) && trees.contains(three)
        })
        .count() as i64,
    )
  }

  fn part_two(&self, input: &str) -> SolverOutput {
    let trees = parse_trees(input);
    SolverOutput::Num(
      trees
        .iter()
        .flat_map(|p0| trees.iter().map(|p1| (*p0, *p1)))
        .filter(|(p0, p1)| p1 > p0)
        .filter(|(p0, p1)| {
          let dx = p1.x - p0.x;
          let dy = p0.y - p1.y;
          let offset = Point::new(dy, dx);
          let one = *p0 + offset;
          let two = *p1 + offset;
          trees.contains(&one) && trees.contains(&two)
        })
        .count() as i64,
    )
  }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Point {
  pub x: usize,
  pub y: usize,
}

impl Point {
  pub fn new(x: usize, y: usize) -> Self {
    Self { x, y }
  }
}

impl Add<Point> for Point {
  type Output = Point;

  fn add(self, rhs: Point) -> Self::Output {
    Point {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
    }
  }
}

impl PartialOrd for Point {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(&other))
  }
}

impl Ord for Point {
  fn cmp(&self, other: &Self) -> Ordering {
    if self.x < other.x || self.y > other.y {
      return Ordering::Less;
    }

    if self.x > other.x && self.y <= other.y {
      return Ordering::Greater;
    }

    Ordering::Equal
  }
}

fn parse_trees(input: &str) -> HashSet<Point> {
  input
    .lines()
    .enumerate()
    .flat_map(|(y, l)| l.chars().enumerate().map(move |(x, c)| (Point { x, y }, c)))
    .filter(|(_, c)| *c == '#')
    .map(|(p, _)| p)
    .collect()
}
