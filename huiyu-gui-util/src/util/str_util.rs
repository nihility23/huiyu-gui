
pub fn is_number(s: &str) -> bool {
    if s.starts_with("+") || s.starts_with("-") {
        return is_all_digits(&s[1..])
    }
    is_all_digits(s)
}

pub fn is_all_digits(s: &str) -> bool {
    if s.is_empty() { return false;};
    s.chars().all(|c| c.is_digit(10))
}