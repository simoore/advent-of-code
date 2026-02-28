fn main() {
    let content = include_str!("../resources/input.txt");
    let mut dial = 50;
    let mut password = 0;

    for line in content.lines() {
        let mut char_itr = line.chars();
        match char_itr.next() {
            Some('R') => {
                let suffix: String = char_itr.collect();
                let rotation: i32 = suffix.parse().expect("Not a valid number");
                dial += rotation % 100;
            }
            Some('L') => {
                let suffix: String = char_itr.collect();
                let rotation: i32 = suffix.parse().expect("Not a valid number");
                dial -= rotation % 100;
            }
            _ => continue,
        };
        if dial > 99 {
            dial -= 100;
        } else if dial < 0 {
            dial += 100;
        }

        if dial == 0 {
            password += 1;
        }
    }
    println!("The password is {}", password);
}
