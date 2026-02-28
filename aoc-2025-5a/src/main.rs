fn main() {
    let content = include_str!("../resources/ingredients.txt");
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut ids: Vec<u64> = Vec::new();
    let lines = content.lines();
    let mut parsing_ranges = true;
    for line in lines {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() {
            if parsing_ranges {
                parsing_ranges = false;
                continue;
            } else {
                break;
            }
        }
        if parsing_ranges {
            let split_line: Vec<&str> = trimmed_line.split('-').collect();
            if split_line.len() != 2 {
                panic!("Incorret number of elements")
            }
            let lb = split_line.get(0).expect("expect lb").parse().expect("lb should be int");
            let ub = split_line.get(1).expect("expect lb").parse().expect("ub should be int");
            ranges.push((lb, ub))
        } else {
            let id = trimmed_line.parse().expect("id should be int");
            ids.push(id);
        }
    }

    let mut fresh_ingredients = 0;
    for id in ids {
        for (lb, ub) in &ranges {
            if *lb < id && id < *ub {
                fresh_ingredients += 1;
                break;
            }
        }
    }

    println!("Number of fresh ingredients {}", fresh_ingredients)
}
