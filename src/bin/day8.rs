fn get_index(seed: usize, mut i: usize) -> usize {
  // 1+2+3+4+5 = 5 * 6/2
  // 1+2+3+4+5+6 = 6 * 7/2
  // 1+2+3+4+5+6+7 = 7 * 8/2
  // 1+2+3+4+5+6+7+8 = 8 * 9/2

  // sum(1..=n) = n * (n+1)/2

  // We want the smallest n such that i <= n(n+1)/2 + seed
  //
  // Solving this as written gives n >= r, so n = ⌈r⌉. But isqrt rounds down,
  // and rewriting ⌈r⌉ as ⌊r⌋ + 1 is wrong whenever r is a whole number.
  // A strict inequality avoids that: the smallest integer n > x is always ⌊x⌋ + 1.
  // Both sides are integers, so we can make it strict:
  //   i - 1 < n(n+1)/2 + seed
  //   n² + n - 2(i - 1 - seed) > 0
  // The left side is zero at
  //   n = (-1 ± √(1 + 8(i - 1 - seed))) / 2 
  //     = (-1 ± √(8(i - seed) - 7)) / 2
  // and positive outside those roots. n >= 0, so only the upper root matters:
  //   n > (√(8(i - seed) - 7) - 1) / 2
  // The smallest such integer is
  //   n = ⌊(√(8(i - seed) - 7) - 1) / 2⌋ + 1
  //     = ⌊(√(8(i - seed) - 7) + 1) / 2⌋
  // √ is generally irrational, so it can't be computed exactly, and a float
  // approximation can land just below a whole number and floor wrong.
  // ⌊√⌋ can be computed exactly (isqrt), and since
  //   ⌊(x + a) / b⌋ = ⌊(⌊x⌋ + a) / b⌋   for integers a, b > 0
  // using it instead of √ gives the same n.
  while i > seed {
    let n = ((8 * (i - seed) - 7).isqrt() + 1) / 2;  // step that wrote position i
    i = n + ( seed + n * (n + 1) / 2 - i );   // i = n + diff  with diff = seed + n(n+1)/2 - i
  }
  i-1
}

fn solve(seed: &str, start: usize, len: usize) -> String {
  let s = seed.as_bytes();
  (start..start + len).map(|i| s[get_index(s.len(), i)] as char).collect()
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let mut v = input.lines().map(|l| l.split_once(": ").unwrap().1);
  let seed = v.next().unwrap();
  let start: usize = v.next().unwrap().parse().unwrap();
  let len: usize = v.next().unwrap().parse().unwrap();


  println!("Part 1: {}", solve(seed, start, len));
  println!("Part 2: {}", solve(seed, start + 100_000_000_000_000, len));
}