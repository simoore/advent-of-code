struct Point {
    x: i64,
    y: i64,
}

fn main() {
    let content = include_str!("../resources/tiles.txt");
    let mut points: Vec<Point> = Vec::new();
    for line in content.lines() {
        let value_strs: Vec<&str> = line.trim().split(',').collect();
        if value_strs.len() != 2 {
            panic!("Not enough numbers");
        }
        let x = value_strs[0].parse().expect("x coord should be number");
        let y = value_strs[1].parse().expect("y coord should be number");
        let point = Point { x, y };
        points.push(point);
    }

    let mut max_size: i64 = 0;

    for p in &points {
        for q in &points {
            let size = ((p.x - q.x).abs() + 1) * ((p.y - q.y).abs() + 1);
            if size > max_size {
                max_size = size;
            }
        }
    }

    println!("Max rectangle is: {}", max_size);
}
