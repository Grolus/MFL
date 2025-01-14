

pub mod all_tokens;
pub use all_tokens::{ComparisonTokenAttribute, TokenAttribute, TokenName};

#[derive(PartialEq, Debug)]
pub struct Token {
    pub name: TokenName,
    pub attribute: TokenAttribute,
}

impl Token {
    pub fn new(name: TokenName, attribute: TokenAttribute) -> Self {
        Self {
            name,
            attribute
        }
    }
    pub fn new_without_attribute(name: TokenName) -> Self {
        Self {
            name,
            attribute: TokenAttribute::NoAttribute
        }
    }
    pub fn new_num(number: f64) -> Self {
        Self::new(
            TokenName::Number,
            TokenAttribute::Numeric(number)
        )
    }
    pub fn new_id(id: &str) -> Self {
        Self::new(
            TokenName::Id,
            TokenAttribute::StringLiteral(id.to_string())
        )
    }
    pub fn new_comparison(comp: ComparisonTokenAttribute) -> Self {
        Self::new(
            TokenName::Comparison,
            TokenAttribute::ComparisonAttribute(comp)
        )
    }
    pub fn new_string(string: &str) -> Self {
        Self::new(
            TokenName::StringLiteral,
            TokenAttribute::StringLiteral(string.to_string())
        )
    }
    pub fn clone_from(other_token: Token) -> Self {
        Self::new(other_token.name, other_token.attribute)
    }
}

impl Clone for Token {
    fn clone(&self) -> Self {
        Self { name: self.name.clone(), attribute: self.attribute.clone() }
    }
}
