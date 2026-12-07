use std::collections::HashMap;
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Pos {
  x: f64,
  y: f64,
}

impl Add for Pos {
  type Output = Pos;
  fn add(self, o: Pos) -> Pos {
    Pos { x: self.x + o.x, y: self.y + o.y }
  }
}

impl Pos {
  fn midpoint(self, o: Pos) -> Pos {
    Pos { x: (self.x + o.x) / 2.0, y: (self.y + o.y) / 2.0 }
  }
}

#[derive(Debug, Clone)]
enum Def {
  At(Pos),
  Offset { from: String, delta: Pos },
  Between(String, String),
}

fn pair(s: &str) -> Pos {
  let (x, y) = s.split_once(',').unwrap();
  Pos { x: x.parse().unwrap(), y: y.parse().unwrap() }
}

fn parse(input: &str) -> HashMap<String, Def> {
  let res = input
    .lines()
    .map(|line| {
      let w: Vec<&str> = line.split_whitespace().collect();
      let def = match w[..] {
        [_, "is", "at", p] => Def::At(pair(p)),
        [_, "is", d, "from", f] => Def::Offset { from: f.into(), delta: pair(d) },
        [_, "is", "between", a, "and", b] => Def::Between(a.into(), b.into()),
        _ => panic!("bad line: {line}"),
      };
      (w[0].into(), def)
    })
    .collect();
  res
}

fn resolve(id: &str, defs: &HashMap<String, Def>, cache: &mut HashMap<String, Pos>) -> Pos {
  if let Some(&p) = cache.get(id) {
    return p;
  }
  let pos = match &defs[id] {
    Def::At(p) => *p,
    Def::Offset { from, delta } => resolve(from, defs, cache) + *delta,
    Def::Between(a, b) => resolve(a, defs, cache).midpoint(resolve(b, defs, cache)),
  };
  cache.insert(id.into(), pos);
  pos
}

fn main() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let defs = parse(&input);
  let mut cache = HashMap::new();
  let shovel = resolve("SHOVEL", &defs, &mut cache);
  let x = resolve("X", &defs, &mut cache);
  println!("SHOVEL at {},{}", shovel.x, shovel.y);
  println!("X at {},{}", x.x, x.y);
}