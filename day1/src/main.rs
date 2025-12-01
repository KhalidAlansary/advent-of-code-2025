use std::fs;

fn main() {
    let input = fs::read_to_string("input").expect("Could not read input from file :(\t");
    let mut position = 50;
    let mut password = 0;
    for line in input.lines() {
        let mut rotation = line[1..].parse::<i32>().unwrap();
        if line.starts_with('L') {
            rotation = -rotation;
        }

        position = (position + rotation).rem_euclid(100);
        if position == 0 {
            password += 1;
        }
    }
    println!("Password is {password}. Christmas is saved :)");
}
