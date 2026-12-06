use std::collections::{hash_map::Entry, HashMap, HashSet, VecDeque};

fn parse(input: &str) -> HashMap<&str, Vec<&str>> {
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

fn center<'a>(connections: &HashMap<&'a str, Vec<&'a str>>) -> &'a str {
  let corners: Vec<&str> = connections
    .iter()
    .filter(|(_, v)| v.len() == 2)
    .map(|(k, _)| *k)
    .collect();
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

fn distances<'a>(connections: &HashMap<&'a str, Vec<&'a str>>, start: &'a str) -> HashMap<&'a str, i32> {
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

fn part2(connections: &HashMap<&str, Vec<&str>>, known: &[(&str, (i32, i32))], target: &str) -> (i32, i32) {
  let dist = distances(connections, target);
  let anchors: Vec<((i32, i32), i32)> = known.iter().map(|&(name, pos)| (pos, dist[name])).collect();

  let ((x0, y0), d0) = anchors[0];
  let candidates: Vec<(i32, i32)> = (-d0..=d0)
    .flat_map(|dx| {
      let dy = d0 - dx.abs();
      [(x0 + dx, y0 + dy), (x0 + dx, y0 - dy)]
    })
    .filter(|&(x, y)| anchors.iter().all(|&((ax, ay), d)| (x - ax).abs() + (y - ay).abs() == d))
    .collect();
  
  println!("Candidates: {:?}", candidates);
  candidates[0]
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let connections = parse(&input);
  println!("Center: {}", center(&connections));
  let (x, y) = part2(&connections, &[("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))], "2026");
  // let (x, y) = part2(&connections, &[("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20))], "7");
  println!("Light 4: {x},{y}");
}