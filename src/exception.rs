
pub fn raise_exception(message: &str) {
    println!("{}", message);
    panic!();
}

pub fn lexical_error(message: &str) {
    raise_exception(&format!("Lexical error: {}", message));
}

pub fn syntax_error(message: &str) {
    raise_exception(&format!("Syntax error: {}", message));
}



