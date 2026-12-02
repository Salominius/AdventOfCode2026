fn solve(s: &str) -> [i64; 2] {
  let positions = std::collections::HashMap::from([
    ('r', 0),
    ('o', 1),
    ('y', 2),
    ('g', 3),
    ('b', 4),
    ('v', 5)
  ]);

  let mut pos: i64 = 0;
  let mut distance: i64 = 0;
  for c in s.trim().chars() {
    let next_pos = positions.get(&c).copied().unwrap();
    distance += (next_pos - pos).rem_euclid(6);
    distance += if next_pos == pos { 6 } else { 0 };
    pos = next_pos;
  }

  let mut longest_distane: i64 = s.trim().len() as i64 * 6 - 5;
  for c in "oygbv".chars() {
    if s.trim().contains(c) {
      break;
    }
    longest_distane += 1;
  }

  [distance, longest_distane]
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let [p1,p2] = solve(&input);
  println!("Distance traveled: {}", p1);
  println!("Longest possible distance: {}", p2);
}