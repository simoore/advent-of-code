fn main() {
    let content = include_str!("../resources/beam.txt");
    let mut laser_count: Vec<usize> = Vec::new();
    for (i, line) in content.lines().enumerate() {
        if i == 0 {
            for c in line.chars() {
                if c == 'S' {
                    laser_count.push(1);
                } else {
                    laser_count.push(0);
                }
            }
        } else if i % 2 == 0 {
            let cs: Vec<char> = line.chars().collect();
            let mut new_laser_count: Vec<usize> = vec![0; laser_count.len()];
            for j in 0..laser_count.len() {
                let c = cs[j];
                if c == '^' {
                    new_laser_count[j - 1] += &laser_count[j];
                    new_laser_count[j + 1] += &laser_count[j];
                } else {
                    new_laser_count[j] += &laser_count[j];
                }
            }
            laser_count = new_laser_count;
        }
    }
    println!("The timelines is {}", laser_count.iter().sum::<usize>())
}
