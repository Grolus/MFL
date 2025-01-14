
// управляющие символы
pub const COMMENT_PREFIX: char = '#';
pub const STRING_LITERAL: char = '"';
pub const NEW_LINE: char = '\n';
pub const SPACE: char = ' ';

// часть кода
pub const DECLARE: &str             = "пусть";
pub const IF: &str                  = "если";
pub const THEN: &str                = "тогда";
pub const ELSE: &str                = "иначе";
pub const AND: &str                 = "и";
pub const OR: &str                  = "или";
pub const NOT: &str                 = "не";
pub const TRUE: &str                = "истина";
pub const FALSE: &str               = "ложь";
pub const SEMICOLON: &str           = ";";
pub const COMMA: &str               = ",";
pub const LEFT_BRACE: &str          = "{";
pub const RIGTH_BRACE: &str         = "}";
pub const LEFT_BRACKET: &str        = "(";
pub const RIGHT_BRACKET: &str       = ")";
pub const COMP_LE: &str             = "<=";
pub const COMP_LT: &str             = "<";
pub const COMP_GT: &str             = ">";
pub const COMP_GE: &str             = ">=";
pub const COMP_EQ: &str             = "==";
pub const COMP_NE: &str             = "!=";
pub const MATH_PLUS: &str           = "+";
pub const MATH_MINUS: &str          = "-";
pub const MATH_MULTIPLICATION: &str = "*";
pub const MATH_DIVISION: &str       = ":";
pub const MATH_POWER: &str          = "^";
pub const ASSIGN: &str              = "=";
pub const REPEAT: &str              = "повторить";
pub const TIMES: &str               = "раз";
pub const BREAK: &str               = "прервать";
pub const PRINT: &str               = "напечатать";
pub const INPUT: &str               = "ввести";
pub const RETURN: &str              = "вернуть";


pub fn is_in_alphabet(character: char) -> bool {
    character.is_alphanumeric() || 
    ['}', '{', '(', ')', '=', '+', '-', '>', '<', '!', '^', ':', '"', ';', ',', ' ', '#', '\n', '.', '*'].contains(&character)
}