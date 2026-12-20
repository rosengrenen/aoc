use std::collections::HashSet;

use aoc_util::{Solver, SolverOutput};
use lazy_regex::regex_captures_iter;

#[derive(Default)]
pub struct Day5;

impl Solver for Day5 {
  fn part_one(&self, input: &str) -> SolverOutput {
    let ops = parse_the_buttons(input);
    let results = mash_the_buttons(&ops, 3);
    SolverOutput::Num(results)
  }

  fn part_two(&self, input: &str) -> SolverOutput {
    let ops = parse_the_buttons(input);
    let results = mash_the_buttons(&ops, usize::MAX);
    SolverOutput::Num(results)
  }
}

fn mash_the_buttons(ops: &[Op], max_presses: usize) -> i64 {
  let mut results = HashSet::<i64>::new();
  let mut check = HashSet::new();
  check.insert(0);
  for i in 0..max_presses {
    let mut new_check = HashSet::new();
    for &state in &check {
      for op in ops {
        if op.can_run(state) {
          let new_state = op.run(state);
          if !results.contains(&new_state) && !check.contains(&new_state) {
            new_check.insert(new_state);
          }
        }
      }
    }

    results.extend(&check);
    if new_check.is_empty() {
      break;
    }

    check = new_check;
  }

  results.extend(&check);
  results.into_iter().sum()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Op {
  Append(i64),
  Mul(i64),
  Div(i64),
  Replace(i64, i64),
  Octalize,
  Backspace,
}

impl Op {
  pub fn can_run(&self, state: i64) -> bool {
    match self {
      Op::Append(_) => state < 1000,
      Op::Mul(n) => n * state < 10000,
      Op::Div(_) => true,
      Op::Replace(_, _) => true,
      Op::Octalize => state < 4096,
      Op::Backspace => true,
    }
  }

  pub fn run(&self, state: i64) -> i64 {
    match self {
      Op::Append(n) => state * 10 + n,
      Op::Mul(n) => state * n,
      Op::Div(n) => state / n,
      Op::Replace(from, to) => state
        .to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap(),
      Op::Octalize => format!("{:o}", state).parse().unwrap(),
      Op::Backspace => state / 10,
    }
  }
}

fn parse_the_buttons(input: &str) -> Vec<Op> {
  regex_captures_iter!("\\[([^\\]]+)\\]", input)
    .map(|x| x.extract())
    .map(|(_, [op])| {
      if op == "bksp" {
        return Op::Backspace;
      }

      if op == "oct" {
        return Op::Octalize;
      }

      if let Some(mul) = op.strip_prefix("*") {
        return Op::Mul(mul.parse().unwrap());
      }

      if let Some(div) = op.strip_prefix("/") {
        return Op::Div(div.parse().unwrap());
      }

      if let Some((from, to)) = op.split_once("->") {
        return Op::Replace(from.parse().unwrap(), to.parse().unwrap());
      }

      Op::Append(op.parse().unwrap())
    })
    .collect::<Vec<_>>()
}
