enum Operator {
    Add,
    Mul,
}

fn main() {
    let content = include_str!("../resources/math.txt");
    let mut values: Vec<Vec<u64>> = Vec::new();
    let mut operators: Vec<Operator> = Vec::new();
    let mut expected_length: Option<usize> = None;
    let lines = content.lines();
    for (i, line) in lines.enumerate() {
        if i == 4 {
            for item in line.split(' ') {
                let item = item.trim();
                if item.is_empty() {
                    continue;
                }
                let op = match item {
                    "+" => Operator::Add,
                    "*" => Operator::Mul,
                    _ => panic!("Unexpected operator"),
                };
                operators.push(op);
            }
            if operators.len() != expected_length.unwrap() {
                panic!("Did not find the correct number of operators");
            }
        } else {
            let mut line_values: Vec<u64> = Vec::new();
            for item in line.split(' ') {
                let item = item.trim();
                if item.is_empty() {
                    continue;
                }
                let value = item.parse().expect("value should be a number");
                line_values.push(value);
            }
            if i == 0 {
                expected_length = Some(line_values.len());
            } else if line_values.len() != expected_length.unwrap() {
                panic!("Did not find the correct number of values");
            }
            values.push(line_values);
        }
        
        
    }

    let mut sum: u64 = 0;
    for i in 0..expected_length.unwrap() {
        let v0 = values.first().unwrap().get(i).unwrap();
        let v1 = values.get(1).unwrap().get(i).unwrap();
        let v2 = values.get(2).unwrap().get(i).unwrap();
        let v3 = values.get(3).unwrap().get(i).unwrap();
        match operators.get(i).unwrap() {
            Operator::Add => {
                sum += v0 + v1 + v2 + v3;
            }
            Operator::Mul => {
                sum += v0 * v1 * v2 * v3;
            }
        }
    }

    println!("The sum is {}", sum)
}
