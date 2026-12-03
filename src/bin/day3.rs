fn solve(input: &str) -> [u64; 2] {
  let grid = input
    .lines()
    .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
    .collect::<Vec<_>>();

  let height = grid.len();
  let width = grid[0].len();
  let mut aligned_squares = 0;
  let mut rotated_squares = 0;
  for r in 0..height {
    for c in 0..width {
      let max_square_size = std::cmp::min(height - r, width - c) - 1;
      for size in 1..=max_square_size {
        // Aligned Squares:
        if grid[r][c] && grid[r][c + size] && grid[r + size][c + size] && grid[r + size][c] {
          aligned_squares += 1;
        }
        // Rotated Squares:
        for offset in 1..size {
          if grid[r][c + offset] && grid[r + offset][c + size] && grid[r + size][c + size - offset] && grid[r + size - offset][c] {
            rotated_squares += 1;
          }
        }
      }
    }
  }
  [aligned_squares, aligned_squares + rotated_squares]
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let [p1, p2] = solve(&input);
  println!("Aligned squares: {p1}");
  println!("All squares: {p2}");
}