fn main() {
    let content = include_str!("../resources/invalid_ids.txt");
    let mut sum: u64 = 0;

    for id_range in content.split(',') {
        let ids: Vec<&str> = id_range.split('-').map(|x| x.trim()).collect();
        if ids.len() != 2 {
            panic!("Incorrect number of ids");
        }
        let lower_range: u64 = ids[0].parse().expect("Not a valid number");
        let upper_range: u64 = ids[1].parse().expect("Not a valid number");

        for i in lower_range..=upper_range {
            let id = i.to_string();
            if id.len() % 2 == 0 {
                let mid = id.len() / 2;
                if id[..mid] == id[mid..] {
                    let id_value: u64 = id.parse().expect("Not a valid number");
                    sum += id_value;
                }
            }
        }
    }

    println!("The sum is {}", sum);
}
