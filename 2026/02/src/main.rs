use std::fs;
use std::path::Path;

fn main() {
    let p1 = p1();
    println!("p1: {}", p1);

    let p2  = p2();
    println!("p2: {}", p2);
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


fn p2() -> usize {
    let f_path = Path::new("inputs/p2.txt");

    let pattern = "roygbv";
    let path_str = fs::read_to_string(f_path).unwrap();
    let mut path_arr = path_str.chars().collect::<Vec<char>>();

    let mut count = 0;
    let mut curr_idx = 0;

    while path_arr.len() > 0 {
        let mut most_dist = 0;
        let mut most_dist_idx = 0;
        let mut most_dist_pattern_idx = 0;
        
        let mut i = 0;
        while i < path_arr.len() {
            let next_step_idx = pattern.find(path_arr[i]).unwrap();
            let steps ;
            
            if next_step_idx == curr_idx {
                most_dist = pattern.len();
                most_dist_idx = i;
                most_dist_pattern_idx = next_step_idx;
                break;
            }
            
            if next_step_idx < curr_idx {
                steps = pattern.len() - (curr_idx.abs_diff(next_step_idx));
            } else {
                steps = next_step_idx - curr_idx;
            }
            
            if steps > most_dist {
                most_dist = steps;
                most_dist_idx = i;
                most_dist_pattern_idx = next_step_idx;
            }
            
            i += 1;
        }
       
       count += most_dist;
        path_arr.remove(most_dist_idx);
       curr_idx = most_dist_pattern_idx;

    }

    return count;
}
