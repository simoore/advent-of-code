#[derive(Debug, PartialEq)]
enum Operator {
    Add,
    Mul,
}

struct Problem {
    values: Vec<u64>,
    op: Option<Operator>,
}

impl Problem {
    fn new() -> Self {
        Problem {
            values: Vec::new(),
            op: None,
        }
    }

    fn add_value(&mut self, value: u64) {
        self.values.push(value);
    }

    fn eval(&self) -> u64 {
        match self.op {
            Some(Operator::Add) => self
                .values
                .iter()
                .copied()
                .reduce(std::ops::Add::add)
                .expect("reduce should work"),
            Some(Operator::Mul) => self
                .values
                .iter()
                .copied()
                .reduce(std::ops::Mul::mul)
                .expect("reduce should work"),
            None => {
                panic!("Should not be none");
            }
        }
    }
}

fn main() {
    let content = include_str!("../resources/math.txt");
    let lines: Vec<Vec<char>> = content
        .lines()
        .map(|x| x.trim().chars().collect())
        .collect();
    let l1 = &lines[0];
    let l2 = &lines[1];
    let l3 = &lines[2];
    let l4 = &lines[3];
    let l5 = &lines[4];
    let mut sum: u64 = 0;
    let mut problem = Problem::new();
    for i in 0..l1.len() {
        let c1 = l1[i];
        let c2 = l2[i];
        let c3 = l3[i];
        let c4 = l4[i];
        let c5 = l5.get(i);
        if c1 == ' ' && c2 == ' ' && c3 == ' ' && c4 == ' ' && (c5 == Some(&' ') || c5.is_none()) {
            sum += problem.eval();
            problem = Problem::new();
            continue;
        }
        let value: u64 = format!("{}{}{}{}", c1, c2, c3, c4)
            .trim()
            .parse()
            .expect("This should be a number");
        problem.add_value(value);
        match c5 {
            Some('+') => {
                if problem.op.is_some() {
                    panic!("Should not be set")
                }
                problem.op = Some(Operator::Add);
            }
            Some('*') => {
                if problem.op.is_some() {
                    panic!("Should not be set")
                }
                problem.op = Some(Operator::Mul);
            }
            _ => {}
        }
    }
    sum += problem.eval();
    println!("The sum is {}", sum)
}
