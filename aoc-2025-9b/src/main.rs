use std::cmp::{max, min};

#[derive(Clone)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(Clone)]
struct Rectangle {
    c1: Point,
    c2: Point,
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

    let mut filter1: Vec<Rectangle> = Vec::new();

    for i in 0..points.len() - 1 {
        for j in i + 1..points.len() {
            let p = &points[i];
            let q = &points[j];
            let mut valid_rectangle = true;
            for r in &points {
                if min(p.x, q.x) < r.x
                    && r.x < max(p.x, q.x)
                    && min(p.y, q.y) < r.y
                    && r.y < max(p.y, q.y)
                {
                    valid_rectangle = false;
                    break;
                }
            }
            if valid_rectangle {
                filter1.push(Rectangle {
                    c1: p.clone(),
                    c2: q.clone(),
                });
            }
        }
    }

    let mut filter2: Vec<Rectangle> = Vec::new();

    for r in &filter1 {
        let rmin = min(r.c1.x, r.c2.x);
        let rmax = max(r.c1.x, r.c2.x);
        let cmin = min(r.c1.y, r.c2.y);
        let cmax = max(r.c1.y, r.c2.y);
        let mut valid_rectangle = true;
        for i in 0..points.len() {
            let ii = i;
            let jj = if i + 1 < points.len() { i + 1 } else { 0 };
            let pi = &points[ii];
            let pj = &points[jj];

            if pi.x == pj.x {
                if rmin < pi.x && pi.x < rmax && min(pi.y, pj.y) <= cmin && cmax <= max(pi.y, pj.y)
                {
                    valid_rectangle = false;
                    break;
                }
            } else if pi.y == pj.y {
                if cmin < pi.y && pi.y < cmax && min(pi.x, pj.x) <= rmin && rmax <= max(pi.x, pj.x)
                {
                    valid_rectangle = false;
                    break;
                }
            } else {
                panic!("Expect either vertical or horizontal edge");
            }
        }
        if valid_rectangle {
            filter2.push(r.clone());
        }
    }

    let mut max_size: i64 = 0;

    for r in filter2 {
        let size = ((r.c1.x - r.c2.x).abs() + 1) * ((r.c1.y - r.c2.y).abs() + 1);
        if size > max_size {
            max_size = size;
        }
    }
    println!("Max rectangle is: {}", max_size);
}
