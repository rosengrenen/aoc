use std::collections::HashMap;

use aoc_util::{Solver, SolverOutput};

#[derive(Default)]
pub struct Day1;

impl Solver for Day1 {
  fn part_one(&self, input: &str) -> SolverOutput {
    let numbers = parse_list(input);
    let mut occurences = HashMap::<i64, i64>::new();
    for n in numbers {
      *occurences.entry(n).or_default() += 1;
    }

    let mut occurences = occurences.into_iter().collect::<Vec<_>>();
    occurences.sort_by_key(|&(_, n)| -n);

    SolverOutput::Num(occurences.into_iter().map(|(n, _)| n).take(3).product())
  }

  fn part_two(&self, input: &str) -> SolverOutput {
    let numbers = parse_list(input);
    let mut occurences = HashMap::<i64, i64>::new();
    for n in numbers {
      *occurences.entry(n).or_default() += 1;
    }

    let mut occurences = occurences.into_iter().collect::<Vec<_>>();
    occurences.sort_by_key(|&(_, n)| n);

    SolverOutput::Num(occurences.into_iter().map(|(n, _)| n).take(3).product())
  }
}

fn parse_list(input: &str) -> Vec<i64> {
  input.lines().map(|l| l.parse().unwrap()).collect()
}
