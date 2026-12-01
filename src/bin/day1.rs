use itertools::Itertools;

fn solve(s: &str) -> [u64; 2] {
  let arr = s
    .lines()
    .map(|s| s.trim().parse::<u64>().unwrap())
    .counts()
    .into_iter()
    .sorted_unstable_by_key(|&(_val, f)| f)
    .map(|(v, _f)| v)
    .collect_vec();
  let p1 = arr.iter().rev().take(3).product();
  let p2 = arr.iter().take(3).product();
  [p1, p2]
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let [p1, p2] = solve(&input);
  println!("Product of most common IDs: {}", p1);
  println!("Product of least common IDs: {}", p2);
}