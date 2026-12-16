use std::{cmp::Ordering, collections::HashMap};

use aoc_util::{Solver, SolverOutput};

#[derive(Default)]
pub struct Day2;

impl Solver for Day2 {
  fn part_one(&self, input: &str) -> SolverOutput {
    let program = parse_program(input);
    let mut steps = 0;
    let mut prev = 0;
    for cur in program {
      steps += (5 + cur - prev) % 6 + 1;
      prev = cur;
    }

    SolverOutput::Num(steps)
  }

  fn part_two(&self, input: &str) -> SolverOutput {
    let mut program = parse_program(input);
    program.sort_by_key(|&x| if x == 0 { -6 } else { -x });
    let mut steps = 0;
    let mut prev = 0;
    for cur in program {
      steps += (5 + cur - prev) % 6 + 1;
      prev = cur;
    }

    SolverOutput::Num(steps)
  }
}

fn parse_program(input: &str) -> Vec<i64> {
  input
    .as_bytes()
    .iter()
    .map(|b| match b {
      b'r' => 0,
      b'o' => 1,
      b'y' => 2,
      b'g' => 3,
      b'b' => 4,
      b'v' => 5,
      _ => unreachable!(),
    })
    .collect()
}
