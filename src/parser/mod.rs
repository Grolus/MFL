
use crate::token::Token;

pub mod part_of_code;
use part_of_code::{PartOfCode, InstructionSet, SyntaxTreeNode};

pub fn parse(tokens: Vec<Token>) -> Result<SyntaxTreeNode, String> {
    if tokens.is_empty() {
        return Err(crate::exception::compile_lexical_error("пустой код"))
    }
    InstructionSet::new(tokens).parse()
}




// #[cfg(test)]
// mod tests {
//     use super::*;
//     use TokenName::*;
//     use crate::token::all_tokens::ComparisonTokenAttribute;
//     #[test]
//     fn test_split_to_instructions() {
//         let tokens = vec![
//             Token::new_without_attribute(Declare),
//             Token::new_without_attribute(Assign),
//             Token::new_num(6.12),
//             Token::new_without_attribute(Semicolon),
//             Token::new_id("x"),
//             Token::new_without_attribute(Assign),
//             Token::new_num(3.9),
//             Token::new_without_attribute(Semicolon)
//         ];
//         let splited_tokens = vec![
//             Instruction::new(vec![
//                 Token::new_without_attribute(Declare),
//                 Token::new_without_attribute(Assign),
//                 Token::new_num(6.12),
//             ]),
//             Instruction::new(vec![
//                 Token::new_id("x"),
//                 Token::new_without_attribute(Assign),
//                 Token::new_num(3.9),
//             ])
//         ];
//         assert_eq!(split_to_instructions(tokens), splited_tokens);
        
//         let tokens = vec![
//             Token::new_without_attribute(TokenName::If),
//             Token::new_id("x"),
//             Token::new_comparison(ComparisonTokenAttribute::EQ),
//             Token::new_id("y"),
//             Token::new_without_attribute(TokenName::LeftBrace),
//             Token::new_id("x"),
//             Token::new_without_attribute(TokenName::Assign),
//             Token::new_num(0.0),
//             Token::new_without_attribute(TokenName::Semicolon),
//             Token::new_without_attribute(TokenName::Print),
//             Token::new_id("x"),
//             Token::new_without_attribute(TokenName::RightBrace),
//             Token::new_without_attribute(TokenName::Else),
//             Token::new_without_attribute(TokenName::LeftBrace),
//             Token::new_id("y"),
//             Token::new_without_attribute(TokenName::Assign),
//             Token::new_num(0.0),
//             Token::new_without_attribute(TokenName::RightBrace)
//         ];
//         let splited_tokens = vec![
//             Instruction::new(vec![
//                 Token::new_without_attribute(TokenName::If),
//                 Token::new_id("x"),
//                 Token::new_comparison(ComparisonTokenAttribute::EQ),
//                 Token::new_id("y"),
//                 Token::new_without_attribute(TokenName::LeftBrace),
//                 Token::new_id("x"),
//                 Token::new_without_attribute(TokenName::Assign),
//                 Token::new_num(0.0),
//                 Token::new_without_attribute(TokenName::Semicolon),
//                 Token::new_without_attribute(TokenName::Print),
//                 Token::new_id("x"),
//                 Token::new_without_attribute(TokenName::RightBrace),
//                 Token::new_without_attribute(TokenName::Else),
//                 Token::new_without_attribute(TokenName::LeftBrace),
//                 Token::new_id("y"),
//                 Token::new_without_attribute(TokenName::Assign),
//                 Token::new_num(0.0),
//                 Token::new_without_attribute(TokenName::RightBrace)
//             ])
//         ];
//         assert_eq!(split_to_instructions(tokens), splited_tokens);

//         let tokens = vec![
//             Token::new_without_attribute(Declare),
//             Token::new_id("x"),
//             Token::new_num(5.0),
//             Token::new_without_attribute(MathPower),
//             Token::new_id("y"),
//             Token::new_without_attribute(Semicolon),
//             Token::new_without_attribute(TokenName::If),
//             Token::new_id("x"),
//             Token::new_comparison(ComparisonTokenAttribute::EQ),
//             Token::new_id("y"),
//             Token::new_without_attribute(TokenName::LeftBrace),
//             Token::new_id("x"),
//             Token::new_without_attribute(TokenName::Assign),
//             Token::new_num(0.0),
//             Token::new_without_attribute(TokenName::Semicolon),
//             Token::new_without_attribute(TokenName::Print),
//             Token::new_id("x"),
//             Token::new_without_attribute(TokenName::RightBrace),
//             Token::new_without_attribute(TokenName::Else),
//             Token::new_without_attribute(TokenName::LeftBrace),
//             Token::new_id("y"),
//             Token::new_without_attribute(TokenName::Assign),
//             Token::new_num(0.0),
//             Token::new_without_attribute(TokenName::RightBrace),
//             Token::new_without_attribute(Semicolon),
//             Token::new_id("y"),
//             Token::new_without_attribute(Assign),
//             Token::new_num(7.123)
//         ];
//         let splited_tokens = vec![
//             Instruction::new(vec![
//                 Token::new_without_attribute(Declare),
//                 Token::new_id("x"),
//                 Token::new_num(5.0),
//                 Token::new_without_attribute(MathPower),
//                 Token::new_id("y"),
//             ]),
//             Instruction::new(vec![
//                 Token::new_without_attribute(TokenName::If),
//                 Token::new_id("x"),
//                 Token::new_comparison(ComparisonTokenAttribute::EQ),
//                 Token::new_id("y"),
//                 Token::new_without_attribute(TokenName::LeftBrace),
//                 Token::new_id("x"),
//                 Token::new_without_attribute(TokenName::Assign),
//                 Token::new_num(0.0),
//                 Token::new_without_attribute(TokenName::Semicolon),
//                 Token::new_without_attribute(TokenName::Print),
//                 Token::new_id("x"),
//                 Token::new_without_attribute(TokenName::RightBrace),
//                 Token::new_without_attribute(TokenName::Else),
//                 Token::new_without_attribute(TokenName::LeftBrace),
//                 Token::new_id("y"),
//                 Token::new_without_attribute(TokenName::Assign),
//                 Token::new_num(0.0),
//                 Token::new_without_attribute(TokenName::RightBrace)
//             ]),
//             Instruction::new(vec![
//                 Token::new_id("y"),
//                 Token::new_without_attribute(Assign),
//                 Token::new_num(7.123)
//             ])
//         ];
//         assert_eq!(split_to_instructions(tokens), splited_tokens)
//     }
// }
