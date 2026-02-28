fn compare(tick: i32, turn: i32, init_pass: i32, init_dial: i32) -> (i32, i32) {
    let mut password = init_pass;
    let mut dial = init_dial;
    // tick = 1  # or -1 for going left
    for _ in 0..turn {
        dial += tick;
        dial %= 100;
        if dial == 0 {
            password += 1
        }
    }
    (password, dial)
}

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
                let (expected_password, expected_dial) = compare(1, rotation, password, dial);
                password += (dial + rotation) / 100;
                dial = (dial + rotation) % 100;
                if expected_password != password {
                    println!("R{}: password {} dial {}", rotation, password, dial);
                    println!(
                        "Expected password {} dial {}",
                        expected_password, expected_dial
                    );
                    panic!("assert fail")
                }
            }
            Some('L') => {
                let suffix: String = char_itr.collect();
                let rotation: i32 = suffix.parse().expect("Not a valid number");
                let (expected_password, expected_dial) = compare(-1, rotation, password, dial);
                if dial == 0 {
                    password += rotation / 100;
                } else {
                    password += (rotation - dial + 100) / 100;
                }
                dial = (dial - (rotation % 100) + 100) % 100;
                if expected_password != password {
                    println!("L{}: password {} dial {}", rotation, password, dial);
                    println!(
                        "Expected password {} dial {}",
                        expected_password, expected_dial
                    );
                    panic!("assert fail")
                }
            }
            _ => continue,
        };
    }
    println!("The password is {}", password);
}
