use std::fs;

fn main() {
    let content = fs::read_to_string("input.txt").unwrap();

    let result = run(content);

    println!("Result: {}", result);
}

fn fewer_number_instructions(pattern: &str) -> u64 {
    pattern.len() as u64
}

fn run(content: String) -> u64 {
    let mut result = 0;

    for line in content.split_terminator("\n") {
        result += fewer_number_instructions(line);
    }

    result
}

#[cfg(test)]
mod tests {
    use crate::{fewer_number_instructions, run};

    #[test]
    fn test_0() {
        assert_eq!(3, fewer_number_instructions("rgbrgbrgbr"))
    }

    #[test]
    fn test_1() {
        assert_eq!(5, fewer_number_instructions("o??v???y"))
    }

    #[test]
    fn test_2() {
        assert_eq!(4, fewer_number_instructions("??bg?v??"))
    }

    #[test]
    fn test_3() {
        assert_eq!(1, fewer_number_instructions("??b?????"))
    }

    #[test]
    fn test_4() {
        assert_eq!(1, fewer_number_instructions("???"))
    }

    #[test]
    fn test_5() {
        assert_eq!(2, fewer_number_instructions("?rv"))
    }

    #[test]
    fn test_run() {
        assert_eq!(
            16,
            run(String::from(
                "rgbrgbrgbr
o??v???y
??bg?v??
??b?????
???"
            ))
        )
    }
}
