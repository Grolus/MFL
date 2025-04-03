
pub fn compile_error(error_name: &str, message: &str) -> String {
    String::from(
        format!("{}: {}", error_name, message)
    )
}

pub fn compile_lexical_error(message: &str) -> String {
    compile_error("Лексическая ошибка", message)
}

pub fn compile_name_error(undefined_name: &str) -> String {
    compile_error("Ошибка именования", &format!("неизвестное имя: '{}'", undefined_name))
}

pub fn compile_syntax_error(msg: &str) -> String {
    compile_error("Синтаксическая ошибка", msg)
}

pub fn compile_base_syntax_error() -> String {
    compile_error("Синтаксическая ошибка", "невозможно обработать часть кода")
}

pub fn compile_base_semantic_error() -> String {
    compile_semantic_error("неизвестная ошибка")
}

pub fn compile_semantic_error(msg: &str) -> String {
    compile_error("Семантическая ошибка", msg)
}

pub fn compile_base_boolean_expression_error() -> String {
    compile_semantic_error("Ошибка в построении булевого выражения")
}

pub fn compile_base_math_error() -> String {
    compile_semantic_error("Операнд математического выражения должен быть числом")
}

