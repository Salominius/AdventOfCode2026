use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet, VecDeque};

fn solve(g: &str) -> (u32, u32) {
  let g = g.as_bytes();
  let width = g.iter().position(|&c| c == b'\n').unwrap_or(g.len()) + 1; // '\n' acts as a wall column
  let dirs = [1, width, !0, width.wrapping_neg()]; // usize equivalents of [1, width, -1, -width] with wrapping arithmetic
    let blocked = |i: usize| g.get(i).is_none_or(|c| b"#\n".contains(c));
  let all = |c| (0..g.len()).filter(move |&i| g[i] == c);

  let mut dist = vec![u32::MAX; g.len()];
  let mut q: VecDeque<usize> = all(b'S').collect();
  q.iter().for_each(|&i| dist[i] = 0);
  while let Some(i) = q.pop_front() {
    for j in dirs.map(|d| i.wrapping_add(d)) {
      if !blocked(j) && dist[j] == u32::MAX {
        dist[j] = dist[i] + 1;
        q.push_back(j);
      }
    }
  }

  let start: Vec<usize> = all(b'@').collect();
  let p1 = start.iter().map(|&i| dist[i]).sum();

  let h = |s: &[usize]| s.iter().map(|&i| dist[i]).max().unwrap(); // heuristic: max distance to shelter
  let mut seen = HashSet::new();
  let mut heap = BinaryHeap::from([(Reverse(h(&start)), 0, start)]); // (Reverse(steps + heuristic), steps, state): lowest estimated total first, ties → most steps taken
  let p2 = loop {
    let (Reverse(f), n, s) = heap.pop().expect("unsolvable grid");
    if f == n { break n; } // h == 0: everyone sheltered
    if !seen.insert(s.clone()) { continue; }
    for d in dirs {
      let t: Vec<usize> = s.iter().map(|&i| Some(i.wrapping_add(d)).filter(|&j| !blocked(j)).unwrap_or(i)).collect();
      if !seen.contains(&t) {
        heap.push((Reverse(n + 1 + h(&t)), n + 1, t));
      }
    }
  };
  (p1, p2)
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap().replace("\r\n", "\n");
  let (p1, p2): (Vec<u32>, Vec<u32>) = input.trim().split("\n\n").map(solve).unzip();
  println!("Part 1: {}", p1.iter().map(|&x| u64::from(x)).product::<u64>());
  println!("Part 2: {}", p2.iter().map(|&x| u64::from(x)).product::<u64>());
}