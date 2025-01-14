
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TokenName {
    Semicolon,
    Comma,

    Id,
    Number,

    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,

    Comparison,
    MathPlus,
    MathMinus,
    MathMultiplication,
    MathDivision,
    MathPower,

    Assign,
    Declare,

    StringLiteral,

    Repeat,
    Times,
    Break,
    If,
    Then,
    Else,
    And,
    Or,
    Not,
    True,
    False,

    Return,

    Print,
    Input,
}

#[derive(PartialEq, Debug)]
pub enum TokenAttribute {
    Numeric(f64),
    StringLiteral(String),
    ComparisonAttribute(ComparisonTokenAttribute),
    NoAttribute
}

impl Clone for TokenAttribute {
    fn clone(&self) -> Self {
        match self {
            Self::Numeric(arg0) => Self::Numeric(arg0.clone()),
            Self::StringLiteral(arg0) => Self::StringLiteral(arg0.clone()),
            Self::ComparisonAttribute(arg0) => Self::ComparisonAttribute(arg0.clone()),
            Self::NoAttribute => Self::NoAttribute,
        }
    }
}

#[derive(PartialEq, Debug, Clone)]
pub enum ComparisonTokenAttribute {
    LE,
    LT,
    GE,
    GT,
    EQ,
    NE
}
