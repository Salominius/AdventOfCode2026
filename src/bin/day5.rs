use std::collections::HashSet;

#[derive(Debug, PartialEq)]
enum Op { Append(u64), Mul(u64), Div(u64), Replace(String, String), Oct, Bksp }

fn parse_op(t: &str) -> Option<Op> {
  let t = t.strip_prefix('[')?.strip_suffix(']')?;
  Some(match t {
    "oct" => Op::Oct,
    "bksp" => Op::Bksp,
    _ if let Some(n) = t.strip_prefix('*') => Op::Mul(n.parse().ok()?),
    _ if let Some(n) = t.strip_prefix('/') => Op::Div(n.parse().ok()?),
    _ if let Some((a, b)) = t.split_once("->") => Op::Replace(a.into(), b.into()),
    _ => Op::Append(t.parse().ok()?),
  })
}

fn parse_ops(s: &str) -> Option<Vec<Op>> {
  s.split_whitespace().map(parse_op).collect()
}

fn apply(op: &Op, v: u64) -> Option<u64> {
  match op {
    Op::Append(a) => format!("{v}{a}").parse().ok(),
    Op::Mul(a) => v.checked_mul(*a),
    Op::Div(a) => v.checked_div(*a),
    Op::Replace(a, b) => v.to_string().replace(a, b).parse().ok(),
    Op::Oct => format!("{v:o}").parse().ok(),
    Op::Bksp => Some(v / 10),
  }
}

fn part1(ops: &[Op], moves: usize) -> HashSet<u64> {
  let mut reachable = HashSet::from([0]);
  for _ in 0..moves {
    let new: Vec<u64> = reachable
      .iter()
      .flat_map(|&r| ops.iter().filter_map(move |op| apply(op, r)))
      .collect();
    reachable.extend(new);
  }
  reachable
}

fn part2(ops: &[Op]) -> HashSet<u64> {
  let mut reachable = HashSet::from([0]);
  loop {
    let new: Vec<u64> = reachable
      .iter()
      .flat_map(|&r| ops.iter().filter_map(move |op| apply(op, r)))
      .filter(|&r| r < 10_000)
      .collect();
    let old_size = reachable.len();
    reachable.extend(new);
    if reachable.len() == old_size {
      break;
    }
  }
  reachable
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let ops = parse_ops(&input).unwrap();
  println!("Part 1: {}", part1(&ops, 3).iter().sum::<u64>());
  println!("Part 2: {}", part2(&ops).iter().sum::<u64>());
}