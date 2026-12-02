fn solve(input: &str) -> [u64; 2] {
  let colors = input.trim().as_bytes();
  let (mut pos, mut distance, mut min_non_red) = (0, 0, 6);
  
  for &c in colors {
    let next_pos = match c {
      b'r' => 0,
      b'o' => 1,
      b'y' => 2,
      b'g' => 3,
      b'b' => 4,
      b'v' => 5,
      _ => panic!("invalid color: {:?}", c as char),
    };

    if next_pos != 0 {
      min_non_red = min_non_red.min(next_pos);
    }

    distance += (next_pos + 5 - pos) % 6 + 1;
    pos = next_pos;
  }
  [distance, 6 * colors.len() as u64 + min_non_red - 6]
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let [distance, longest] = solve(&input);
  println!("Distance traveled: {distance}");
  println!("Longest possible distance: {longest}");
}