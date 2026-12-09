use std::fmt::Display;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Button {
    APPEND(usize),
    MULTIPLY(usize),
    DIVIDE(usize),
    REPLACE(usize, usize),
    OCT,
    BACKSPACE,
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::APPEND(v) => write!(f, "APPEND({})", v),
            Button::BACKSPACE => write!(f, "BACKSPACE()"),
            Button::DIVIDE(v) => write!(f, "DIVIDE({})", v),
            Button::MULTIPLY(v) => write!(f, "MULTIPLY({})", v),
            Button::OCT => write!(f, "OCT()"),
            Button::REPLACE(n, p) => write!(f, "REPLACE({}, {})", n, p),
            _ => write!(f, "(??)"),
        }
    }
}
