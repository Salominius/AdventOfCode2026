#[derive(PartialEq)]
enum Direction {
  Up,
  Down,
  Left,
  Right,
}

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

fn can_connect(x: i32, y: i32, grid: &Grid, direction: Direction) -> Option<bool> {
  match grid.get(x, y) {
    Some(b'.') => None,
    Some(b'|') => Some(direction == Direction::Up || direction == Direction::Down),
    Some(b'-') => Some(direction == Direction::Left || direction == Direction::Right),
    Some(b'F') => Some(direction == Direction::Down || direction == Direction::Right),
    Some(b'7') => Some(direction == Direction::Down || direction == Direction::Left),
    Some(b'L') => Some(direction == Direction::Up || direction == Direction::Right),
    Some(b'J') => Some(direction == Direction::Up || direction == Direction::Left),
    _ => Some(false), // '#' and off the board
  }
}

fn repair_board(grid: &mut Grid) {
  let mut changed = true;
  while changed {
    changed = false;
    for y in 0..grid.height {
      for x in 0..grid.width {
        let elem = grid.get(x as i32, y as i32).unwrap();
        if elem != b'.' {
          continue;
        }
        let (xi, yi) = (x as i32, y as i32);
        let sides = [
          can_connect(xi, yi - 1, grid, Direction::Down),
          can_connect(xi, yi + 1, grid, Direction::Up),
          can_connect(xi - 1, yi, grid, Direction::Right),
          can_connect(xi + 1, yi, grid, Direction::Left),
        ];

        let count = |v: bool| sides.iter().filter(|&&s| s == Some(v)).count();
        let maybe = match (count(true), count(false)) {
          (2, _) => false, // two sides demand a connection: the Maybes stay closed
          (_, 2) => true,  // two sides are blocked: the Maybes must connect
          _ => continue,   // not decidable yet
        };

        let new_elem = match sides.map(|s| s.unwrap_or(maybe)) {
          [true, true, false, false] => b'|',
          [false, false, true, true] => b'-',
          [false, true, false, true] => b'F',
          [false, true, true, false] => b'7',
          [true, false, false, true] => b'L',
          [true, false, true, false] => b'J',
          _ => continue,
        };
        grid.cells[y * grid.width + x] = new_elem;
        changed = true;
      }
    }
  }
}

fn get_print_time(grid: &Grid) -> u64 {
  let mut total_time = 0;
  for y in 0..grid.height {
    for x in 0..grid.width {
      let elem: u8 = grid.get(x as i32, y as i32).unwrap();
      let base = match elem {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
      };
      total_time += base * (1 + 1000*x + y) as u64;
    }
  }
  total_time
}

fn main() {
  let mut grid = Grid::parse(&std::fs::read_to_string("input.txt").unwrap());
  repair_board(&mut grid);
  println!("Print time: {}", get_print_time(&grid));
}