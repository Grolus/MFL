

pub mod all_tokens;
pub use all_tokens::{ComparisonTokenAttribute, TokenAttribute, TokenName};

#[derive(PartialEq, Debug)]
pub struct Token {
    pub name: TokenName,
    pub attribute: TokenAttribute,
    pub snippet: String,
}

impl Token {
    pub fn new(name: TokenName, attribute: TokenAttribute, snippet: String) -> Self {
        Self {
            name,
            attribute,
            snippet
        }
    }
    pub fn new_without_attribute(name: TokenName) -> Self {
        Self::new(
            name,
            TokenAttribute::NoAttribute,
            token_name_to_string(name)
        )
    }
    pub fn new_num(number: f64) -> Self {
        Self::new(
            TokenName::Number,
            TokenAttribute::Numeric(number),
            number.to_string()
        )
    }
    pub fn new_id(id: &str) -> Self {
        Self::new(
            TokenName::Id,
            TokenAttribute::StringLiteral(id.to_string()),
            id.to_string()
        )
    }
    pub fn new_comparison(comp: ComparisonTokenAttribute) -> Self {
        use ComparisonTokenAttribute::*;
        Self::new(
            TokenName::Comparison,
            TokenAttribute::ComparisonAttribute(comp.clone()),
            String::from(match comp {
                LE => "<=",
                LT => "<",
                GE => ">=",
                GT => ">",
                EQ => "==",
                NE => "!="
            })
        )
    }
    pub fn new_string(string: &str) -> Self {
        Self::new(
            TokenName::StringLiteral,
            TokenAttribute::StringLiteral(string.to_string()),
            format!("\"{}\"", string)
        )
    }
    pub fn clone_from(other_token: Token) -> Self {
        Self::new(other_token.name, other_token.attribute, other_token.snippet)
    }
}

impl Clone for Token {
    fn clone(&self) -> Self {
        Self { name: self.name.clone(), attribute: self.attribute.clone(), snippet: self.snippet.clone() }
    }
}

fn token_name_to_string(token_name: TokenName) -> String {
    use TokenName::*;
    String::from(match token_name {
        Semicolon => ";",
        Comma => ",",

        LeftBrace => "{",
        RightBrace => "}",
        LeftBracket => "(",
        RightBracket => ")",

        MathPlus => "+",
        MathMinus => "-",
        MathMultiplication => "*",
        MathDivision => "/",
        MathPower => "^",

        Assign => "=",
        Declare => "пусть",

        Repeat => "повторить",
        Times => "раз",
        Break => "прервать",
        If => "если",
        Then => "тогда",
        Else => "иначе",
        And => "и",
        Or => "или",
        Not => "не",
        True => "истина",
        False => "ложь",

        Return => "вернуть",

        Print => "напечатать",
        Input => "ввести",

        _ => "<>"
    })
}

