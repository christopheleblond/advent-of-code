use std::fs;

fn main() {
    let input_file = "input.txt";
    let program = fs::read_to_string(input_file).unwrap();

    let result = run(vec!['r', 'o', 'y', 'g', 'b', 'v'], program);

    println!("Result: {}", result);
}

fn run(waypoints: Vec<char>, program: String) -> u64 {
    let mut current_index = 0;

    let steps = program.chars().collect::<Vec<char>>();
    let mut current_step = 0;
    let mut sum: u64 = if steps[0] == waypoints[0] {
        waypoints.len() as u64
    } else {
        0
    };

    loop {
        if steps[current_step] == waypoints[current_index] {
            current_step += 1;
            if current_step >= steps.len() {
                break;
            }
        }

        sum += 1;

        // next waypoint
        current_index += 1;
        if current_index == waypoints.len() {
            current_index = 0;
        }
    }

    sum
}

#[cfg(test)]
mod tests {
    use crate::run;

    #[test]
    fn test_run_11() {
        assert_eq!(
            11,
            run(vec!['r', 'o', 'y', 'g', 'b', 'v'], String::from("roygbv"))
        );
    }

    #[test]
    fn test_run_30() {
        assert_eq!(
            30,
            run(vec!['r', 'o', 'y', 'g', 'b', 'v'], String::from("vbgyor"))
        );
    }

    #[test]
    fn test_run_35() {
        assert_eq!(
            35,
            run(vec!['r', 'o', 'y', 'g', 'b', 'v'], String::from("vvvvvv"))
        );
    }
}
