#[derive(Clone)]
struct Grid {
    data: Vec<Vec<u32>>,
}

impl Grid {
    fn map_char(c: char) -> u32 {
        match c {
            '@' => 1,
            '.' => 0,
            _ => {
                panic!("Unexpected character {}", c);
            }
        }
    }

    fn new() -> Grid {
        let content = include_str!("../resources/rolls.txt");
        let mut data: Vec<Vec<u32>> = Vec::new();
        for line in content.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let row: Vec<u32> = line.trim().chars().map(Self::map_char).collect();
            data.push(row);
        }
        for row in &data {
            if row.len() != data.first().expect("first row should exist").len() {
                panic!("Rows should be of same length");
            }
        }
        Grid { data }
    }

    fn set(&mut self, r_idx: usize, c_idx: usize, value: u32) {
        let row = self.data.get_mut(r_idx).expect("r_idx should be ok");
        *row.get_mut(c_idx).expect("c_idx should be ok") = value;
    }

    fn accessible(&self) -> (u32, Grid) {
        let n_rows = self.data.len();
        let n_cols = self.data.first().expect("first row should exist").len();
        let mut n_accessible = 0;
        let mut new_grid = self.clone();
        for r_idx in 0..n_rows {
            for c_idx in 0..n_cols {
                let is_roll = self
                    .data
                    .get(r_idx)
                    .expect("row should exist")
                    .get(c_idx)
                    .expect("column should exist")
                    == &1;
                if !is_roll {
                    continue;
                }
                let mut neighbours = 0;
                let row_top = if r_idx == 0 {
                    None
                } else {
                    self.data.get(r_idx - 1)
                };
                if let Some(row_top) = row_top {
                    neighbours += if c_idx == 0 {
                        &0
                    } else {
                        row_top.get(c_idx - 1).unwrap_or(&0)
                    };
                    neighbours += row_top.get(c_idx).unwrap_or(&0);
                    neighbours += row_top.get(c_idx + 1).unwrap_or(&0);
                }
                if let Some(row_same) = self.data.get(r_idx) {
                    neighbours += if c_idx == 0 {
                        &0
                    } else {
                        row_same.get(c_idx - 1).unwrap_or(&0)
                    };
                    neighbours += row_same.get(c_idx + 1).unwrap_or(&0);
                }
                if let Some(row_bottom) = self.data.get(r_idx + 1) {
                    neighbours += if c_idx == 0 {
                        &0
                    } else {
                        row_bottom.get(c_idx - 1).unwrap_or(&0)
                    };
                    neighbours += row_bottom.get(c_idx).unwrap_or(&0);
                    neighbours += row_bottom.get(c_idx + 1).unwrap_or(&0);
                }
                if neighbours < 4 {
                    n_accessible += 1;
                    new_grid.set(r_idx, c_idx, 0);
                }
            }
        }
        (n_accessible, new_grid)
    }
}

fn main() {
    let mut grid = Grid::new();
    let mut total_accessible = 0;
    loop {
        let (n_accessible, new_grid) = grid.accessible();
        grid = new_grid;
        total_accessible += n_accessible;
        if n_accessible == 0 {
            break;
        }
    }
    println!("Number accessible {}", total_accessible);
}
