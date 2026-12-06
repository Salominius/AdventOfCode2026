use std::collections::{hash_map::Entry, HashMap, HashSet, VecDeque};

type Graph<'a> = HashMap<&'a str, Vec<&'a str>>;

fn parse(input: &str) -> Graph<'_> {
  let mut connections = HashMap::<&str, Vec<&str>>::new();
  for line in input.lines() {
    let (l, rs) = line.split_once('-').unwrap();
    connections.entry(l).or_default().extend(rs.split(','));
    for r in rs.split(',') {
      connections.entry(r).or_default().push(l);
    }
  }
  connections
}

fn corners<'a>(connections: &Graph<'a>) -> Vec<&'a str> {
  connections.iter().filter(|(_, v)| v.len() == 2).map(|(k, _)| *k).collect()
}

fn center<'a>(connections: &Graph<'a>) -> &'a str {
  let corners = corners(connections);
  let mut seen: HashSet<&str> = corners.iter().copied().collect();
  let mut queue: VecDeque<&str> = corners.iter().copied().collect();
  let mut last = "";
  while let Some(node) = queue.pop_front() {
    last = node;
    for &next in &connections[node] {
      if seen.insert(next) {
        queue.push_back(next);
      }
    }
  }
  last
}

fn distances<'a>(connections: &Graph<'a>, start: &'a str) -> HashMap<&'a str, i32> {
  let mut dist = HashMap::from([(start, 0)]);
  let mut queue = VecDeque::from([start]);
  while let Some(node) = queue.pop_front() {
    let d = dist[node];
    for &next in &connections[node] {
      if let Entry::Vacant(e) = dist.entry(next) {
        e.insert(d + 1);
        queue.push_back(next);
      }
    }
  }
  dist
}

/// Grid coordinates of every node, in a frame with one corner at (0, 0).
fn coordinates<'a>(connections: &Graph<'a>) -> HashMap<&'a str, (i32, i32)> {
  let corners = corners(connections);
  let a_distances = distances(connections, corners[0]);
  let b = *corners[1..].iter().min_by_key(|&&c| a_distances[c]).unwrap();
  let b_distances = distances(connections, b);
  let w = a_distances[b];
  // For every node:
  // * a_distances[node] = x + y 
  // * b_distances[node] = (w - x) + y
  // => 2 equations, 2 unknowns: x = (a - b + w) / 2, y = (a + b - w) / 2 
  connections.keys().map(|&n| (n, ((a_distances[n] - b_distances[n] + w) / 2, (a_distances[n] + b_distances[n] - w) / 2))).collect()
}

/// Applies a rotation and/or reflection to the coordinates. The transformation is encoded in the bits of `s`:
/// bit 0 mirrors x, bit 1 mirrors y, bit 2 swaps the axes.
fn transform(s: u8, (x, y): (i32, i32)) -> (i32, i32) {
  let x = if s & 1 != 0 { -x } else { x };
  let y = if s & 2 != 0 { -y } else { y };
  if s & 4 != 0 { (y, x) } else { (x, y) }
}

fn part2(connections: &Graph, known: &[(&str, (i32, i32))], target: &str) -> (i32, i32) {
  let positions = coordinates(connections);
  let (anchor, (anchor_x, anchor_y)) = known[0];
  (0..8)
    .find_map(|s| {
      let (t_anchor_x, t_anchor_y) = transform(s, positions[anchor]);
      let (dx, dy) = (anchor_x - t_anchor_x, anchor_y - t_anchor_y);
      let locate = |node: &str| {
        let (x, y) = transform(s, positions[node]);
        (x + dx, y + dy)
      };
      known.iter().all(|&(node, pos)| locate(node) == pos).then(|| locate(target))
    })
    .expect("no rotation or reflection matches the known positions")
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let connections = parse(&input);
  println!("Center: {}", center(&connections));
  let (x, y) = part2(&connections, &[("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))], "2026");
  // let (x, y) = part2(&connections, &[("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20))], "7");
  println!("Light 4: {x},{y}");
}