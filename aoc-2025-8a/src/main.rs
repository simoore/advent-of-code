struct Point {
    x: i32,
    y: i32,
    z: i32,
}

struct Distance {
    i: usize,
    j: usize,
    dist: f64,
}

struct DisjointSetUnion {
    parents: Vec<usize>,
    size: Vec<usize>,
}

impl DisjointSetUnion {
    fn new(n: usize) -> Self {
        Self {
            parents: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, i: usize) -> usize {
        if self.parents[i] == i {
            i
        } else {
            self.parents[i] = self.find(self.parents[i]);
            self.parents[i]
        }
    }

    fn union(&mut self, i: usize, j: usize) {
        let root_i = self.find(i);
        let root_j = self.find(j);
        if root_i != root_j {
            self.parents[root_j] = root_i;
            self.size[root_i] += self.size[root_j];
            self.size[root_j] = 0;
        }
    }

    fn get_sorted_sizes(&self) -> Vec<usize> {
        let mut sorted_sizes = self.size.clone();
        sorted_sizes.sort_by(|a, b| b.cmp(a));
        sorted_sizes
    }
}

fn norm(p1: &Point, p2: &Point) -> f64 {
    let x: f64 = (p1.x - p2.x).into();
    let y: f64 = (p1.y - p2.y).into();
    let z: f64 = (p1.z - p2.z).into();
    let norm_2: f64 = x * x + y * y + z * z;
    norm_2.sqrt()
}

fn main() {
    let content = include_str!("../resources/circuits.txt");
    let mut points: Vec<Point> = Vec::new();
    for line in content.lines() {
        let value_strs: Vec<&str> = line.trim().split(',').collect();
        if value_strs.len() != 3 {
            panic!("Not enough numbers");
        }
        let x = value_strs[0].parse().expect("x coord should be number");
        let y = value_strs[1].parse().expect("y coord should be number");
        let z = value_strs[2].parse().expect("z coord should be number");
        let point = Point { x, y, z };
        points.push(point);
    }

    let mut distances: Vec<Distance> = Vec::new();
    for i in 0..points.len() - 1 {
        for j in i + 1..points.len() {
            let dist = norm(&points[i], &points[j]);
            distances.push(Distance { i, j, dist });
        }
    }
    distances.sort_by(|a, b| a.dist.partial_cmp(&b.dist).expect("No NaNs here"));

    let mut dsu = DisjointSetUnion::new(points.len());
    for (i, d) in distances.iter().enumerate() {
        if i == 1000 {
            break;
        }
        dsu.union(d.i, d.j);
    }

    let sorted_sizes = dsu.get_sorted_sizes();
    let result = sorted_sizes[0] * sorted_sizes[1] * sorted_sizes[2];
    println!("The product is {}", result);
}
