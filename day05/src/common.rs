#[derive(Debug, PartialEq, Eq)]
pub enum Button {
    APPEND(usize),
    MULTIPLY(usize),
    DIVIDE(usize),
    REPLACE(usize, usize),
    OCT,
    BACKSPACE,
}
