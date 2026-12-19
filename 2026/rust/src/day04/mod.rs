use std::{
  cmp::Ordering,
  collections::{HashMap, HashSet},
  ops::Add,
};

use aoc_util::{Solver, SolverOutput};
use itertools::Itertools;

#[derive(Default)]
pub struct Day4;

impl Solver for Day4 {
  fn part_one(&self, input: &str) -> SolverOutput {
    let barcodes = parse_barcodes(input);
    SolverOutput::Num(
      barcodes
        .into_iter()
        .map(|barcode| calc_barcode(&barcode))
        .sum(),
    )
  }

  fn part_two(&self, input: &str) -> SolverOutput {
    let barcodes = parse_barcodes(&input.replace('\n', ""));
    SolverOutput::Num(
      barcodes
        .into_iter()
        .map(|barcode| calc_barcode(&barcode))
        .sum(),
    )
  }
}

fn calc_barcode(barcode: &[Option<char>]) -> i64 {
  for m in 1..=barcode.len() {
    if (0..m).all(|o| {
      barcode
        .iter()
        .skip(o)
        .step_by(m)
        .filter_map(|c| *c)
        .unique()
        .count()
        <= 1
    }) {
      return m as i64;
    }
  }

  unreachable!()
}

fn parse_barcodes(input: &str) -> Vec<Vec<Option<char>>> {
  input
    .lines()
    .map(|l| {
      l.chars()
        .map(|c| if c == '?' { None } else { Some(c) })
        .collect()
    })
    .collect()
}
