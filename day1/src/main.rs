use std::fs;

fn main() {
    let input = fs::read_to_string("input").expect("Could not read input from file :(\t");
    let mut position = 50;
    let mut password = 0;
    for line in input.lines() {
        let distance = line[1..].parse::<i32>().unwrap();
        password += distance / 100;
        let mut rotation = distance % 100;
        if line.starts_with('L') {
            rotation = -rotation;
        }

        position += rotation;
        if (position <= 0 || position >= 100) && (position != rotation) {
            password += 1;
        }
        position = position.rem_euclid(100);
    }
    println!("Password is {password}. Christmas is saved :)");
}
