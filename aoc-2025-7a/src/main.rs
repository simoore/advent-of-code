fn main() {
    let content = include_str!("../resources/beam.txt");
    let mut laser_index: Vec<usize> = Vec::new();
    let mut splits: u32 = 0;
    for (i, line) in content.lines().enumerate() {
        if i == 0 {
            for (j, c) in line.chars().enumerate() {
                if c == 'S' {
                    laser_index.push(j);
                    break;
                }
            }
        } else if i % 2 == 0 {
            let cs: Vec<char> = line.chars().collect();
            let mut new_laser_index: Vec<usize> = Vec::new();
            for idx in laser_index {
                let c = cs[idx];
                if c == '^' {
                    if let Some(last_idx) = new_laser_index.last() {
                        if last_idx != &(idx - 1) {
                            new_laser_index.push(idx - 1);
                        }
                    } else {
                        new_laser_index.push(idx - 1);
                    }
                    new_laser_index.push(idx + 1);
                    splits += 1;
                } else if let Some(last_idx) = new_laser_index.last() {
                    if last_idx != &idx {
                        new_laser_index.push(idx);
                    }
                } else {
                    new_laser_index.push(idx);
                }
            }
            laser_index = new_laser_index;
        }
    }
    println!("The splits is {}", splits)
}
