use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    // dbg!(&args);

    let file_path = &args[1];
    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    let pattern: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let colors: Vec<char> = contents.chars().collect();

    let mut curr: usize = pattern.iter().position(|&c| c == 'r').unwrap();
    let mut ans: usize = 0;
    let length = pattern.len();

    for color in colors {
        if let Some(target) = pattern.iter().position(|&c| c == color) {
            if target > curr {
                ans += target - curr;
            } else {
                ans += (length - curr) + target;
            }
            println!("{color}");
            println!("{ans}");
            curr = target;
        }
    }

    println!("{ans}");
}