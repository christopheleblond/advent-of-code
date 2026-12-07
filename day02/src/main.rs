use std::fs;

fn main() {
    let program = fs::read_to_string("input.txt").unwrap();

    let result = run(program);

    println!("Result: {}", result.1);
}

fn run(program: String) -> (String, u64) {
    let waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut program_steps = program.trim().chars().collect::<Vec<char>>();
    let mut rearraged: String = String::new();
    let mut current: char = 'r';
    let mut sum: u64 = 0;
    let mut current_dist = 6;
    let mut found = false;
    loop {
        found = false;
        for i in 0..6 {
            let next_char = at_distance(current, 6 - i, &waypoints);

            if let Some(next) = pop_first_char(&mut program_steps, next_char) {
                current = next;
                rearraged.push(next);
                sum = sum + 6 - i as u64;
                found = true;
                break;
            }
        }

        if rearraged.len() == program_steps.len() {
            break;
        }
        println!("{} => {} ({})", program, rearraged, sum);
    }

    println!("{} => {}", program, rearraged);
    (rearraged, sum)
}

fn distance(waypoints: &Vec<char>, src: char, dest: char) -> usize {
    let src_index = waypoints.iter().position(|p| *p == src).unwrap();
    let dest_index = waypoints.iter().position(|p| *p == dest).unwrap();

    if dest_index > src_index {
        dest_index - src_index
    } else if dest_index == src_index {
        waypoints.len()
    } else {
        // dest_index < src_index
        waypoints.len() - src_index + dest_index
    }
}

fn at_distance(from: char, dist: usize, waypoints: &Vec<char>) -> char {
    let from_index = waypoints.iter().position(|c| *c == from).unwrap();

    if from_index + dist >= waypoints.len() {
        waypoints[(from_index + dist) % waypoints.len()]
    } else {
        waypoints[from_index + dist]
    }
}

fn pop_first_char(waypoints: &mut Vec<char>, search: char) -> Option<char> {
    let index = waypoints.iter().position(|c| *c == search);
    if let Some(found) = index {
        waypoints[found] = '_';
        return Some(search);
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::{at_distance, distance, pop_first_char, run};

    #[test]
    fn distance_test() {
        let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];
        assert_eq!(5, distance(&waypoints, 'r', 'v'));
        assert_eq!(6, distance(&waypoints, 'r', 'r'));
        assert_eq!(6, distance(&waypoints, 'o', 'o'));
        assert_eq!(5, distance(&waypoints, 'o', 'r'));
        assert_eq!(1, distance(&waypoints, 'v', 'r'));
        assert_eq!(1, distance(&waypoints, 'y', 'g'));
    }

    #[test]
    fn pop_first_char_tests() {
        let mut waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];
        assert_eq!('r', pop_first_char(&mut waypoints, 'r').unwrap_or(' '));
        assert_eq!('v', pop_first_char(&mut waypoints, 'v').unwrap_or(' '));
        assert_eq!(None, pop_first_char(&mut waypoints, 'x'));
    }

    #[test]
    fn at_distance_tests() {
        let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];
        assert_eq!('r', at_distance('r', 6, &waypoints));
        assert_eq!('v', at_distance('r', 5, &waypoints));
        assert_eq!('r', at_distance('v', 1, &waypoints));
        assert_eq!('v', at_distance('o', 4, &waypoints));
        assert_eq!('o', at_distance('y', 5, &waypoints));
    }

    #[test]
    fn run_test_32() {
        let res = run(String::from("rybryb"));
        assert_eq!(32, res.1);
        assert_eq!("rrbbyy", res.0);
    }

    #[test]
    fn run_test_33() {
        let res = run(String::from("vrvbvg"));
        assert_eq!(33, res.1);
        assert_eq!("rvvvbg", res.0);
    }

    #[test]
    fn run_test_55() {
        let res = run(String::from("groovyyoyo"));
        assert_eq!(55, res.1);
    }

    #[test]
    fn run_test_103() {
        let res = run(String::from("roygbvroygbvroygbv"));
        assert_eq!(103, res.1);
    }
}
