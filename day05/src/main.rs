use std::{fmt::Display, fs};

use crate::{common::Button, part1::apply_button};
mod common;
mod part1;

#[derive(Debug)]
struct Sequence(Vec<Button>);

fn main() {
    let content = fs::read_to_string("input.txt").unwrap();

    //let result = run2(content);
    let result = run2(String::from("[9] [*9] [/2] [1->9] [oct] [bksp]"));

    println!("Result: {}", result);
}

fn run2(content: String) -> u64 {
    let buttons = part1::parse_buttons(content);
    let mut numbers = Vec::new();
    let mut value = 0;
    let mut prev_value = 0;

    for btn in buttons {
        value = 0;
        loop {
            let new_value = apply_button(value, &btn);
            println!("apply: {:?} => {}", btn, value);
            if new_value > 9999 || new_value == 0 || new_value == prev_value {
                break;
            }
            value = new_value;
            prev_value = new_value;
        }
        println!("--");
    }

    if let Some(result) = numbers.iter().copied().reduce(|acc, cur| acc + cur) {
        result
    } else {
        0
    }
}

fn get_all_sequences(buttons: &Vec<Button>) -> Vec<Sequence> {
    let mut sequences = Vec::new();

    for size in 1..(buttons.len() + 1) {
        let mut seq = Vec::new();
        println!("New seq");

        sequences.push(seq);
    }
    sequences
}

#[cfg(test)]
mod tests {
    use crate::{common::Button, get_all_sequences, run2};

    #[test]
    fn test_get_all_sequences() {
        assert_eq!(
            7,
            get_all_sequences(&vec![
                Button::APPEND(2),
                Button::MULTIPLY(3),
                Button::DIVIDE(5)
            ])
            .len()
        );
    }

    #[test]
    fn test_run2() {
        assert_eq!(
            35332647,
            run2(String::from("[9] [*9] [/2] [1->9] [oct] [bksp]"))
        )
    }
}
