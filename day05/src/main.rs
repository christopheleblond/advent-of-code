use std::{fmt::Display, fs};

use crate::{common::Button, part1::apply_button};
mod common;
mod part1;

#[derive(Debug)]
struct Sequence {
    size: usize,
    buttons: Vec<Button>,
}

impl Sequence {
    fn new(size: usize) -> Self {
        Self {
            size,
            buttons: Vec::new(),
        }
    }

    fn add(&mut self, btn: Button) {
        self.buttons.push(btn);
    }

    fn completed(&self) -> bool {
        self.buttons.len() == self.size
    }
}

impl Display for Sequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut output = String::from("[");
        for btn in &self.buttons {
            output.push_str(&btn.to_string());
            output.push(' ');
        }
        output.push(']');
        write!(f, "{}", output)
    }
}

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

    let sequences = get_all_sequences(&buttons);

    let mut i = 0;
    for seq in sequences {
        println!("Seq: {}", seq);
        i = 0;
        value = 0;
        loop {
            let new_value = apply_button(value, &seq.buttons[i]);
            if new_value > 9999 || new_value == prev_value {
                break;
            }
            println!("apply {}: {} => {}", seq.buttons[i], value, new_value);
            if !numbers.contains(&new_value) {
                numbers.push(new_value);
                println!("N: {}", new_value);
            }
            i += 1;
            if i >= seq.size {
                i = 0;
            }
            value = new_value;
            prev_value = new_value;
        }
    }

    if let Some(result) = numbers.iter().copied().reduce(|acc, cur| acc + cur) {
        result
    } else {
        0
    }
}

fn get_all_sequences(buttons: &Vec<Button>) -> Vec<Sequence> {
    let mut sequences = Vec::new();

    let mut i = 0;

    for (j, btn) in buttons.iter().enumerate() {
        i = j;
        for size in 1..(buttons.len() + 1) {
            let mut seq = Sequence::new(size);
            loop {
                if seq.completed() {
                    break;
                }
                seq.add(buttons[i]);
                i += 1;
                if i >= buttons.len() {
                    i = 0;
                }
            }

            sequences.push(seq);
        }
    }

    sequences
}

#[cfg(test)]
mod tests {
    use crate::{common::Button, get_all_sequences, run2};

    #[test]
    fn test_get_all_sequences() {
        assert_eq!(
            9,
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
