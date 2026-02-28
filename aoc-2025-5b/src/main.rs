fn main() {
    let content = include_str!("../resources/ingredients.txt");
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let lines = content.lines();
    for line in lines {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() {
            break;
        }
        let split_line: Vec<&str> = trimmed_line.split('-').collect();
        if split_line.len() != 2 {
            panic!("Incorret number of elements")
        }
        let lb = split_line.get(0).expect("expect lb").parse().expect("lb should be int");
        let ub = split_line.get(1).expect("expect lb").parse().expect("ub should be int");
        ranges.push((lb, ub))
    }

    let mut fresh_ingredients = 0;
    ranges.sort_by_key(|t| t.0);
    let mut ub_prev = 0;
    for (lb, ub) in ranges {
        if ub_prev >= ub {
            continue;
        } else if lb > ub_prev {
            fresh_ingredients += ub - lb + 1;
        } else {
            fresh_ingredients += ub - ub_prev;
        }
        ub_prev = ub;
    }
    println!("Number of fresh ingredients {}", fresh_ingredients)
}
