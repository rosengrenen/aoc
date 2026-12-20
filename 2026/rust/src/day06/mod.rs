use std::collections::{HashMap, HashSet};

use aoc_util::{Solver, SolverOutput};

#[derive(Default)]
pub struct Day6;

impl Solver for Day6 {
  fn part_one(&self, input: &str) -> SolverOutput {
    let towers = parse_towers(input);
    let mut corners = towers
      .iter()
      .filter(|(_, connections)| connections.len() == 2)
      .map(|(id, _)| id)
      .collect::<HashSet<_>>();
    let mut tower_ids = towers.iter().map(|(id, _)| *id).collect::<HashSet<_>>();
    for c in &corners {
      tower_ids.remove(c);
    }
    loop {
      let mut neighbours = HashSet::new();
      for id in &corners {
        neighbours.extend(&towers[id]);
      }

      println!("towers: {:?}", tower_ids);
      println!("neighbours: {:?}", neighbours);
      corners = HashSet::new();
      for n in neighbours {
        if tower_ids.contains(n) {
          tower_ids.remove(n);
          corners.insert(n);
        }
      }

      if tower_ids.len() <= 1 {
        break;
      }
    }

    SolverOutput::Num(*tower_ids.iter().next().unwrap())
  }

  fn part_two(&self, input: &str) -> SolverOutput {
    SolverOutput::Num(0)
  }
}

fn parse_towers(input: &str) -> HashMap<i64, HashSet<i64>> {
  let towers = input
    .lines()
    .map(|l| {
      let (from, tos) = l.split_once("-").unwrap();
      let from = from.parse().unwrap();
      let tos = tos.split(",").map(|to| to.parse().unwrap());
      (from, tos.collect())
    })
    .collect();
  now_i_can_see_u(towers)
}

fn now_i_can_see_u(blind_towers: HashMap<i64, HashSet<i64>>) -> HashMap<i64, HashSet<i64>> {
  let mut towers = HashMap::new();
  for (tower_id, connecting_towers) in blind_towers {
    let tower_entry = towers.entry(tower_id).or_insert_with(|| HashSet::new());
    tower_entry.extend(&connecting_towers);
    for connecting_id in connecting_towers {
      let connecting_entry = towers
        .entry(connecting_id)
        .or_insert_with(|| HashSet::new());
      connecting_entry.insert(tower_id);
    }
  }

  towers
}
