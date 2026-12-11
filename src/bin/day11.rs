type Range = (i64, i64); // lo > hi means empty

struct Instruction {
  sign: i64,
  n: i64,
  runs: Range,
  skipped: Range,
}

fn parse(input: &str) -> Vec<Instruction> {
  let num = |s: &str| s.parse::<i64>().unwrap();
  input
    .lines()
    .map(|line| {
      let tokens: Vec<&str> = line.split_whitespace().skip(2).collect();
      let (sign, n) = match tokens[..3] {
        ["acc", "+", n] => (1, num(n)),   // n + acc
        [n, "-", "acc"] => (-1, num(n)),  // n - acc
        _ => panic!("bad line: {line}"),
      };
      let (runs, skipped) = match tokens[3..] {
        [] => ((i64::MIN, i64::MAX), (1, 0)),
        ["if", "acc", ">", m] => ((num(m) + 1, i64::MAX), (i64::MIN, num(m))),
        ["if", "acc", "<", m] => ((i64::MIN, num(m) - 1), (num(m), i64::MAX)),
        _ => panic!("bad line: {line}"),
      };
      Instruction { sign, n, runs, skipped }
    })
    .collect()
}

fn part1(instructions: &[Instruction]) -> i64 {
  instructions.iter().fold(2026, |acc, i| {
    if (i.runs.0..=i.runs.1).contains(&acc) { i.n + i.sign * acc } else { acc }
  })
}

fn part2(instructions: &[Instruction]) -> i64 {
  let intersect = |(lo, hi): Range, (a, b): Range| (lo.max(a), hi.min(b));
  let mut ranges = vec![(2026, 2026)];

  // Walk backwards, tracking which ranges end in 2026.
  for i in instructions.iter().rev() {
    ranges = ranges
      .iter()
      .flat_map(|&(lo, hi)| {
        let undone = if i.sign > 0 { (lo - i.n, hi - i.n) } else { (i.n - hi, i.n - lo) };
        [intersect((lo, hi), i.skipped), intersect(undone, i.runs)]
      })
      .filter(|&(lo, hi)| lo <= hi)
      .collect();

    // Merge overlapping or adjacent ranges.
    ranges.sort_unstable();
    ranges.dedup_by(|&mut (lo, hi), (_, end)| { // dedup_by takes |current, last_kept| in this order (for whatever reason)
      let touches = lo <= *end + 1;
      if touches { *end = (*end).max(hi) }
      touches
    });
  }

  ranges.iter().map(|(lo, hi)| hi - lo + 1).sum()
}

fn main() {
  let instructions = parse(&std::fs::read_to_string("input.txt").unwrap());
  println!("Part 1: {}", part1(&instructions));
  println!("Part 2: {}", part2(&instructions));
}