use std::fs;

pub mod day01;

fn main() {
    let input_file = "data/01/input.txt";
    if let Ok(content) = fs::read_to_string(input_file) {
        let result = day01::run(String::from(&content));
        println!("Result: {}", result);
    } else {
        eprint!("Unable to read input file {}", input_file);
    }

    let input_file_2 = "data/01/input_2.txt";
    if let Ok(content) = fs::read_to_string(input_file_2) {
        let result = day01::run2(content);
        println!("Result 2 : {}", result);
    } else {
        eprint!("Error");
    }
}
