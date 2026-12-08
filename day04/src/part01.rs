pub fn fewer_number_instructions(bar_code: &str) -> u64 {
    let n = bar_code.len();
    let mut valid = true;
    for period in 1..n {
        valid = true;
        let instructions = split_barcode(bar_code, period);
        for inst_a in &instructions {
            let mut invalid = false;
            for inst_b in &instructions {
                let validation = validate(inst_a.chars().collect(), inst_b.chars().collect());
                if !validation {
                    invalid = true;
                    break;
                }
            }
            if invalid {
                valid = false;
                break;
            }
        }
        if valid {
            return period as u64;
        }
    }
    bar_code.len() as u64
}

fn split_barcode(barcode: &str, n: usize) -> Vec<String> {
    let mut result = Vec::new();
    let tokens_count = (barcode.len() / n) + (if barcode.len() % n == 0 { 0 } else { 1 });
    for i in 0..tokens_count {
        let start = i * n;
        let end = start + n;

        if end >= barcode.len() {
            result.push(barcode[start..].to_string());
        } else {
            result.push(barcode[start..end].to_string());
        }
    }

    result
}

fn validate(a: Vec<char>, b: Vec<char>) -> bool {
    let mut valid = true;
    if a.len() <= b.len() {
        for (i, c) in a.iter().enumerate() {
            if *c != '?' && b[i] != '?' && *c != b[i] {
                valid = false;
                break;
            }
        }
    } else {
        for (i, c) in b.iter().enumerate() {
            if *c != '?' && a[i] != '?' && *c != a[i] {
                valid = false;
                break;
            }
        }
    }

    valid
}

pub fn run(content: String) -> u64 {
    let mut result = 0;

    for line in content.split_terminator("\n") {
        result += fewer_number_instructions(line);
    }

    result
}

#[cfg(test)]
mod tests {
    use crate::{
        part01::fewer_number_instructions, part01::run, part01::split_barcode, part01::validate,
    };

    #[test]
    fn test_validate() {
        assert!(validate("??".chars().collect(), "ba".chars().collect()))
    }

    #[test]
    fn test_validate_2() {
        assert!(validate("a?".chars().collect(), "ab".chars().collect()))
    }

    #[test]
    fn test_validate_3() {
        assert!(validate("ab".chars().collect(), "ab".chars().collect()))
    }

    #[test]
    fn test_validate_4() {
        assert!(validate("rgb".chars().collect(), "r".chars().collect()))
    }

    #[test]
    fn test_validate_5() {
        assert!(validate("rgb".chars().collect(), "??".chars().collect()))
    }

    #[test]
    fn test_split_barcode() {
        let result = split_barcode("rgbrgcrgd", 3);
        assert_eq!(3, result.len());
        assert_eq!("rgb", result[0]);
        assert_eq!("rgc", result[1]);
        assert_eq!("rgd", result[2]);
    }

    #[test]
    fn test_split_barcode_overflow() {
        let result = split_barcode("rgbrgcrgd", 6);
        assert_eq!(2, result.len());
        assert_eq!("rgbrgc", result[0]);
        assert_eq!("rgd", result[1]);
    }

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
???
?rv"
            ))
        )
    }
}
