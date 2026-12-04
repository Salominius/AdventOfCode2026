/// Determines if a line can be produced by repeating some pattern of length `k`.
/// `?` is a wildcard that matches any character.
fn has_period(line: &[u8], k: usize) -> bool {
  // pattern[j] is the character position j of the pattern must be,
  // or None if only wildcards have been seen there so far.
  let mut pattern: Vec<Option<u8>> = vec![None; k];

  for (i, &c) in line.iter().enumerate() {
    if c == b'?' {
      continue;
    }
    let expected = *pattern[i % k].get_or_insert(c);
    if expected != c {
      return false;
    }
  }
  true
}

fn shortest_period(line: &str) -> usize {
  let bytes = line.as_bytes();
  for k in 1..=bytes.len() {
    if has_period(bytes, k) {
      return k;
    }
  }
  0 // empty line
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  println!("Part 1: {}", input.lines().map(|l| shortest_period(l) as u64).sum::<u64>());
  println!("Part 2: {}", shortest_period(&input.lines().collect::<String>()));
}