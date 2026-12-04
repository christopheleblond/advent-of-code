mod part1;
mod part2;

use crate::part1::run;
use std::fs;

fn main() {
    /*let input_file = "input.txt";
    let program = fs::read_to_string(input_file).unwrap();

    let result = run(vec!['r', 'o', 'y', 'g', 'b', 'v'], program);

    println!("Result: {}", result);*/

    let program = fs::read_to_string("input2.txt").unwrap();
    let result = part2::run2(vec!['r', 'o', 'y', 'g', 'b', 'v'], program);

    println!("Result 2 : {}", result);
}
