use std::fs;
use std::path::Path;

fn main() {
    let p1 = p1();

    println!("p1: {}", p1);
}

fn p1() -> usize {
    let f_path = Path::new("inputs/p1.txt");

    let pattern = "roygbv";
    let path = fs::read_to_string(f_path).unwrap();

    let mut count = 0;
    let mut curr_idx = 0;

    for loc in path.chars() {
        let next_step_idx = pattern.find(loc).unwrap();

        if next_step_idx < curr_idx {
            count += pattern.len() - (curr_idx.abs_diff(next_step_idx));
            curr_idx = next_step_idx;
        } else if next_step_idx == curr_idx {
            count += pattern.len();
        } else {
            count += next_step_idx - curr_idx;
            curr_idx = next_step_idx;
        }
    }

    return count;
}
