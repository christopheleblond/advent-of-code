mod part01;

use std::fs;

fn main() {
    let content = fs::read_to_string("input.txt").unwrap();

    let result = run2(content);

    println!("Result: {}", result);
}

fn run2(content: String) -> u64 {
    let mut barcode = String::new();
    for line in content.split_terminator("\n") {
        barcode.push_str(line);
    }

    let result = part01::fewer_number_instructions(&barcode);

    result
}
