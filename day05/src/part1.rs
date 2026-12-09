use crate::common::Button;

pub fn run(content: String) -> u64 {
    let buttons = parse_buttons(content);
    let mut numbers = Vec::new();

    for btn in &buttons {
        let value = apply_button(0, btn);
        if !numbers.contains(&value) {
            numbers.push(value);
        }

        for btn2 in &buttons {
            let value2 = apply_button(value, btn2);
            if !numbers.contains(&value2) {
                numbers.push(value2);
            }

            for btn3 in &buttons {
                let value3 = apply_button(value2, btn3);
                if !numbers.contains(&value3) {
                    numbers.push(value3);
                }
            }
        }
    }

    if let Some(result) = numbers.iter().copied().reduce(|acc, cur| acc + cur) {
        result
    } else {
        0
    }
}

fn replace_chars(s: u64, n: usize, p: usize) -> u64 {
    let mut result = String::new();
    let pc = format!("{p}");
    for c in format!("{s}").chars() {
        let d = c.to_digit(10).unwrap();
        if d == (n as u32) {
            result.push_str(&pc);
        } else {
            result.push(c);
        }
    }

    result.parse::<u64>().unwrap()
}

pub fn apply_button(current: u64, button: &Button) -> u64 {
    match button {
        Button::APPEND(v) => current * 10 + *v as u64,
        Button::MULTIPLY(v) => current * *v as u64,
        Button::DIVIDE(v) => current / *v as u64,
        Button::OCT => {
            if let Ok(v) = format!("{current:o}").parse::<u64>() {
                v
            } else {
                0
            }
        }
        Button::BACKSPACE => current / 10,
        Button::REPLACE(n, p) => replace_chars(current, *n, *p),
        _ => current,
    }
}

pub fn parse_buttons(content: String) -> Vec<Button> {
    let mut result = Vec::new();

    let split = content.split_whitespace();
    for token in split {
        if let Some(btn) = parse_button(token) {
            result.push(btn);
        } else {
            println!("Button: {} inconnu !", token);
        }
    }

    result
}

fn parse_button(token: &str) -> Option<Button> {
    match token {
        "[oct]" => Some(Button::OCT),
        "[bksp]" => Some(Button::BACKSPACE),
        _ => {
            let chars: Vec<char> = token.chars().collect();
            match chars[1] {
                '*' => Some(Button::MULTIPLY(chars[2].to_digit(10).unwrap_or(0) as usize)),
                '/' => Some(Button::DIVIDE(chars[2].to_digit(10).unwrap_or(0) as usize)),
                c if let Some(n) = c.to_digit(10) => {
                    if token.len() == 3 {
                        Some(Button::APPEND(n as usize))
                    } else if let Some(p) = chars[4].to_digit(10) {
                        Some(Button::REPLACE(n as usize, p as usize))
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::part1::{Button, apply_button, parse_buttons, run};

    #[test]
    fn test_parse_buttons() {
        let buttons = parse_buttons(String::from("[9] [*8] [/2] [oct] [bksp] [1->9]"));
        assert_eq!(6, buttons.len());
        assert_eq!(Button::APPEND(9), buttons[0]);
        assert_eq!(Button::MULTIPLY(8), buttons[1]);
        assert_eq!(Button::DIVIDE(2), buttons[2]);
        assert_eq!(Button::OCT, buttons[3]);
        assert_eq!(Button::BACKSPACE, buttons[4]);
        assert_eq!(Button::REPLACE(1, 9), buttons[5]);
    }

    #[test]
    fn test_apply_button_append() {
        assert_eq!(9, apply_button(0, &Button::APPEND(9)));
        assert_eq!(29, apply_button(2, &Button::APPEND(9)));
        assert_eq!(295, apply_button(29, &Button::APPEND(5)));
        assert_eq!(2950, apply_button(295, &Button::APPEND(0)));
    }

    #[test]
    fn test_apply_button_multiply() {
        assert_eq!(0, apply_button(0, &Button::MULTIPLY(2)));
        assert_eq!(27, apply_button(9, &Button::MULTIPLY(3)));
        assert_eq!(0, apply_button(2, &Button::MULTIPLY(0)));
    }

    #[test]
    fn test_apply_button_divide() {
        assert_eq!(2, apply_button(4, &Button::DIVIDE(2)));
        assert_eq!(4, apply_button(9, &Button::DIVIDE(2)));
        assert_eq!(9, apply_button(9, &Button::DIVIDE(1)));
    }

    #[test]
    fn test_apply_button_oct() {
        assert_eq!(4, apply_button(4, &Button::OCT));
        assert_eq!(173, apply_button(123, &Button::OCT));
        assert_eq!(255, apply_button(173, &Button::OCT));
    }

    #[test]
    fn test_apply_button_bksp() {
        assert_eq!(0, apply_button(9, &Button::BACKSPACE));
        assert_eq!(9, apply_button(91, &Button::BACKSPACE));
        assert_eq!(954, apply_button(9547, &Button::BACKSPACE));
    }

    #[test]
    fn test_apply_button_replace() {
        assert_eq!(1, apply_button(0, &Button::REPLACE(0, 1)));
        assert_eq!(808, apply_button(101, &Button::REPLACE(1, 8)));
        assert_eq!(88, apply_button(11, &Button::REPLACE(1, 8)));
    }

    #[test]
    fn test_run() {
        assert_eq!(4268, run(String::from("[9] [*9] [/2] [1->9] [oct] [bksp]")));
    }
}
