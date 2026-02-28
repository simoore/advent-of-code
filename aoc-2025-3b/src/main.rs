const N_BATTERIES: usize = 12;

fn main() {
    let content = include_str!("../resources/banks.txt");
    let mut sum: u64 = 0;

    for bank_str in content.lines() {
        let joltages: Vec<u32> = bank_str
            .trim()
            .chars()
            .map(|x| x.to_digit(10).expect("to be a digit"))
            .collect();
        if joltages.is_empty() {
            continue;
        }

        let mut bgn_idx = 0;
        let mut end_idx = joltages.len() - N_BATTERIES + 1;
        let mut bankjolts = 0;
        for _ in 0..N_BATTERIES {
            let subjolts = &joltages[bgn_idx..end_idx];
            let (i, v) = subjolts
                .iter()
                .enumerate()
                .rev()
                .max_by_key(|&(_i, v)| v)
                .expect("vector to not be empty");
            bankjolts = bankjolts * 10 + u64::from(*v);
            bgn_idx += i + 1;
            end_idx += 1;
        }
        sum += bankjolts;
    }
    println!("The sum is {}", sum);
}
