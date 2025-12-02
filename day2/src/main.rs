use std::fs;

fn main() {
    let input = fs::read_to_string("input").expect("Failed to read input file :( \t");
    let input = input.trim();
    let mut password = 0;
    for range in input.split(",") {
        let (lower, upper) = range.split_once('-').unwrap();
        let upper = upper.parse::<u64>().unwrap();
        let lower = lower.parse::<u64>().unwrap();
        for i in lower..=upper {
            let s = i.to_string();
            let length = s.len();
            if length % 2 == 0 {
                let (first_half, second_half) = s.split_at(length / 2);
                if first_half == second_half {
                    password += i;
                }
            }
        }
    }
    println!("Password: {}", password);
}
