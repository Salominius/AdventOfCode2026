use derive_more::{DivAssign, Mul, SubAssign};
use std::collections::HashMap;

const EPS: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Default, SubAssign, Mul, DivAssign)]
struct Pos {
  x: f64,
  y: f64,
}

impl Pos {
  fn parse(s: &str) -> Pos {
    let (x, y) = s.split_once(',').unwrap();
    Pos { x: x.parse().unwrap(), y: y.parse().unwrap() }
  }
}

/// Linear equation: `sum(coefficient * variable) = rhs`.
#[derive(Debug, Clone)]
struct Equation {
  row: HashMap<String, f64>, // Variable -> Coefficient
  rhs: Pos,
}

impl Equation {
  /// Builds an equation from (variable, coefficient) pairs; repeated variables add up.
  fn new(terms: &[(&str, f64)], rhs: Pos) -> Equation {
    let mut row = HashMap::new();
    for &(v, k) in terms {
      *row.entry(v.into()).or_default() += k;
    }
    Equation { row, rhs }
  }

  fn parse(line: &str) -> Equation {
    let w: Vec<&str> = line.split_whitespace().collect();
    match w[..] {
      [x, "is", "at", p] => Equation::new(&[(x, 1.0)], Pos::parse(p)), // x = p
      [x, "is", d, "from", f] => Equation::new(&[(x, 1.0), (f, -1.0)], Pos::parse(d)), // x - f = d
      [m, "is", "between", a, "and", b] => Equation::new(&[(m, 2.0), (a, -1.0), (b, -1.0)], Pos::default()), // 2m - a - b = 0
      _ => panic!("bad line: {line}"),
    }
  }

  /// self -= k * other
  fn sub_scaled(&mut self, k: f64, other: &Equation) {
    for (v, c) in &other.row {
      *self.row.entry(v.clone()).or_default() -= k * c;
    }
    self.row.retain(|_, c| c.abs() > EPS);
    self.rhs -= other.rhs * k;
  }
}

/// Divides the whole equation by `k`.
impl std::ops::DivAssign<f64> for Equation {
  fn div_assign(&mut self, k: f64) {
    self.row.values_mut().for_each(|c| *c /= k);
    self.rhs /= k;
  }
}

/// Incremental Gauss-Jordan elimination.
/// `pivots[v]` is an equation with coefficient 1 for `v` and 0 for every other pivot variable.
#[derive(Default)]
struct System {
  pivots: HashMap<String, Equation>,
}

impl System {
  fn add(&mut self, mut eq: Equation) {
    // eliminate all existing pivots from the new equation
    for (v, k) in eq.row.clone() {
      if let Some(p) = self.pivots.get(&v) {
        eq.sub_scaled(k, p);
      }
    }

    // normalize on a new pivot; if nothing is left, the equation was redundant
    let Some(v) = eq.row.iter().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).map(|(v, _)| v.clone()) else {
      return;
    };
    eq /= eq.row[&v];

    // eliminate the new pivot from all existing equations
    for p in self.pivots.values_mut() {
      if let Some(&c) = p.row.get(&v) {
        p.sub_scaled(c, &eq);
      }
    }
    self.pivots.insert(v, eq);
  }

  /// A variable is known once its equation contains nothing but itself.
  fn get(&self, v: &str) -> Option<Pos> {
    self.pivots.get(v).filter(|p| p.row.len() == 1).map(|p| p.rhs)
  }
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let mut sys = System::default();
  input.lines().for_each(|line| sys.add(Equation::parse(line)));

  for id in ["SHOVEL", "X"] {
    let p = sys.get(id).unwrap();
    println!("{id} at {},{}", p.x, p.y);
  }
}