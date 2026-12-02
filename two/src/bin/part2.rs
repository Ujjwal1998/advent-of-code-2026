use std::env;
use std::fs;
use std::collections::HashMap;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    let pattern: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let colors: Vec<char> = contents
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();

    let mut curr: usize = pattern.iter().position(|&c| c == 'r').unwrap();
    let mut ans: usize = 0;
    let length = pattern.len();

    let mut dist_map: HashMap<char, usize> = HashMap::new();
    let mut count_map: HashMap<char, usize> = HashMap::new();

    for &color in &colors {
        *count_map.entry(color).or_insert(0) += 1;
    }

    while !count_map.is_empty() {
        dist_map.clear();

        for &color in count_map.keys() {
            if let Some(target) = pattern.iter().position(|&c| c == color) {
                let dist;

                if target > curr {
                    dist = target - curr;
                } else {
                    dist = (length - curr) + target;
                }

                dist_map.insert(color, dist);
            }
        }

        let mut sorted: Vec<(&char, &usize)> = dist_map.iter().collect();

        sorted.sort_by(|a, b| b.1.cmp(a.1));

        let (&top, &cost) = sorted[0];

        println!("{} {cost}", count_map[&top]);

        ans += cost;

        let count = count_map.get_mut(&top).unwrap();
        *count -= 1;

        if *count == 0 {
            count_map.remove(&top);
        }

        curr = pattern.iter().position(|&c| c == top).unwrap();
    }

    println!("{ans}");
}