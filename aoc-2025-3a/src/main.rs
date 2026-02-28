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
        let (i, v) = joltages[..joltages.len() - 1]
            .iter()
            .enumerate()
            .rev()
            .max_by_key(|&(_i, v)| v)
            .expect("vector to not be empty");

        let subjolts = &joltages[i + 1..];
        let vv = subjolts.iter().max().expect("vector to not be empty");
        let bankjolts = v * 10 + vv;
        sum += u64::from(bankjolts);
    }
    println!("The sum is {}", sum);
}
