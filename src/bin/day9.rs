struct Grid {
  cells: Box<[u8]>,
  width: usize,
  height: usize,
}

impl Grid {
  fn parse(input: &str) -> Self {
    let width = input.lines().next().map_or(0, str::len);
    let cells: Box<[u8]> = input.lines().flat_map(str::bytes).collect();
    let height = if width == 0 { 0 } else { cells.len() / width };
    Grid { cells, width, height }
  }

  fn get(&self, x: i32, y: i32) -> Option<u8> {
    if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
      return None;
    }
    Some(self.cells[y as usize * self.width + x as usize])
  }
}

/// Each piece, its base print time, and which sides it opens: [up, down, left, right].
const PIECES: [(u8, u64, [bool; 4]); 6] = [
  (b'|', 2, [true, true, false, false]),
  (b'-', 3, [false, false, true, true]),
  (b'F', 5, [false, true, false, true]),
  (b'7', 7, [false, true, true, false]),
  (b'L', 11, [true, false, false, true]),
  (b'J', 13, [true, false, true, false]),
];

/// Neighbour offsets in the same [up, down, left, right] order. The side opposite k is k ^ 1.
const OFFSETS: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

/// Whether each neighbour of (x, y) connects to it; None for an undecided '.'.
fn sides(grid: &Grid, x: usize, y: usize) -> [Option<bool>; 4] {
  std::array::from_fn(|k| match grid.get(x as i32 + OFFSETS[k].0, y as i32 + OFFSETS[k].1) {
    Some(b'.') => None,
    c => Some(PIECES.iter().any(|&(p, _, open)| Some(p) == c && open[k ^ 1])),
  })
}

/// Which sides a '.' must connect, if its known sides already decide it.
fn resolve(sides: [Option<bool>; 4]) -> Option<[bool; 4]> {
  let count = |v: bool| sides.iter().filter(|&&s| s == Some(v)).count();
  let maybe = match (count(true), count(false)) {
    (2, _) => false,
    (_, 2) => true,
    _ => return None,
  };
  Some(sides.map(|s| s.unwrap_or(maybe)))
}

fn piece(connected: [bool; 4]) -> Option<u8> {
  PIECES.iter().find(|p| p.2 == connected).map(|p| p.0)
}

struct UnionFind {
  parent: Box<[usize]>,
  size: Box<[usize]>,
}

impl UnionFind {
  fn new(n: usize) -> Self {
    UnionFind { parent: (0..n).collect(), size: vec![1; n].into() }
  }

  fn find(&mut self, mut i: usize) -> usize {
    while self.parent[i] != i {
      self.parent[i] = self.parent[self.parent[i]];
      i = self.parent[i];
    }
    i
  }

  fn union(&mut self, a: usize, b: usize) {
    let (a, b) = (self.find(a), self.find(b));
    if a == b { return; }
    let (big, small) = if self.size[a] >= self.size[b] { (a, b) } else { (b, a) };
    self.parent[small] = big;
    self.size[big] += self.size[small];
  }
}

/// Fills in '.' cells. With `single_circuit`, also uses that the board is one circuit:
/// a '.' must not connect to a cell it is already linked to, unless that closes the full circuit.
fn repair(grid: &mut Grid, single_circuit: bool) {
  let w = grid.width;
  let total = grid.cells.iter().filter(|&&c| c != b'#').count();
  let neighbour = |i: usize, k: usize| (i as i32 + OFFSETS[k].0 + OFFSETS[k].1 * w as i32) as usize;
  let mut uf = UnionFind::new(grid.cells.len());

  // Group every connection that is already certain.
  for i in 0..grid.cells.len() {
    let s = sides(grid, i % w, i / w);
    for k in 0..4 {
      if s[k] == Some(true) { uf.union(i, neighbour(i, k)); }
    }
  }

  let mut changed = true;
  while changed {
    changed = false;
    for i in 0..grid.cells.len() {
      if grid.cells[i] != b'.' { continue; }
      let mut s = sides(grid, i % w, i / w);
      let root = uf.find(i);
      if single_circuit && uf.size[root] < total { // otherwise this may close the full circuit
        for k in 0..4 {
          if s[k].is_none() && uf.find(neighbour(i, k)) == root {
            s[k] = Some(false); // same group: connecting would close a sub-circuit
          }
        }
      }
      let Some(conn) = resolve(s) else { continue };
      let Some(p) = piece(conn) else { continue };
      grid.cells[i] = p;
      for k in 0..4 {
        if conn[k] { uf.union(i, neighbour(i, k)); }
      }
      changed = true;
    }
  }
}

fn get_print_time(grid: &Grid) -> u64 {
  grid.cells.iter().enumerate().map(|(i, &c)| {
    let base = PIECES.iter().find(|p| p.0 == c).map_or(0, |p| p.1);
    base * (1 + 1000 * (i % grid.width) + i / grid.width) as u64
  }).sum()
}

fn main() {
  let mut grid = Grid::parse(&std::fs::read_to_string("input.txt").unwrap());
  repair(&mut grid, false);
  println!("Part 1: {}", get_print_time(&grid));
  repair(&mut grid, true);
  println!("Part 2: {}", get_print_time(&grid));
}
