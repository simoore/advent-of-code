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
            let mid = id.len() / 2;
            let mut invalid = false;

            for j in 1..=mid {
                if id.len() % j != 0 {
                    continue;
                }

                let chunks = id.len() / j;
                let mut chunks_equal = 1;
                for k in 0..(chunks - 1) {
                    if id[j * k..j * (k + 1)] == id[j * (k + 1)..j * (k + 2)] {
                        chunks_equal += 1;
                    }
                }

                if chunks_equal == chunks {
                    invalid = true;
                    break;
                }
            }

            if invalid {
                sum += i;
            }
        }
    }

    println!("The sum is {}", sum);
}
