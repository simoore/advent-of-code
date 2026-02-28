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

    fn get(&self, r_idx: usize, c_idx: usize) -> u32 {
        *self
            .data
            .get(r_idx)
            .expect("row should exist")
            .get(c_idx)
            .expect("column should exist")
    }

    fn accessible(&self) -> u32 {
        let n_rows = self.data.len();
        let n_cols = self.data.first().expect("first row should exist").len();
        let mut n_accessible = 0;
        for r_idx in 0..n_rows {
            for c_idx in 0..n_cols {
                if self.get(r_idx, c_idx) == 0 {
                    continue;
                }
                let mut neighbours = 0;
                if r_idx != 0 {
                    if let Some(row_top) = self.data.get(r_idx - 1) {
                        if c_idx != 0 {
                            neighbours += row_top.get(c_idx - 1).unwrap_or(&0);
                        }
                        neighbours += row_top.get(c_idx).unwrap_or(&0);
                        neighbours += row_top.get(c_idx + 1).unwrap_or(&0);
                    }
                }
                if let Some(row_same) = self.data.get(r_idx) {
                    if c_idx != 0 {
                        neighbours += row_same.get(c_idx - 1).unwrap_or(&0);
                    }
                    neighbours += row_same.get(c_idx + 1).unwrap_or(&0);
                }
                if let Some(row_bottom) = self.data.get(r_idx + 1) {
                    if c_idx != 0 {
                        neighbours += row_bottom.get(c_idx - 1).unwrap_or(&0);
                    }
                    neighbours += row_bottom.get(c_idx).unwrap_or(&0);
                    neighbours += row_bottom.get(c_idx + 1).unwrap_or(&0);
                }
                if neighbours < 4 {
                    n_accessible += 1;
                }
            }
        }
        n_accessible
    }
}

fn main() {
    let grid = Grid::new();
    println!("Number accessible {}", grid.accessible());
}
