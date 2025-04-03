
use crate::token::{Token, TokenName};
use super::{PartOfCode, SyntaxTreeNode, Instruction};

pub struct InstructionSet {
    tokens: Vec<Token>
}


impl PartOfCode for InstructionSet {
    fn new(tokens: Vec<Token>) -> Self { 
        Self { tokens }
    }
    fn get_tokens(&self) -> Vec<Token> {
        self.tokens.clone()
    }
    fn parse(self) -> Result<SyntaxTreeNode, String> {
        let instructions: Vec<Instruction> = self.split_many(Token::new_without_attribute(TokenName::Semicolon));
        let mut parsed_instructions: Vec<Box<SyntaxTreeNode>> = Vec::new();
        for instr in instructions {
            parsed_instructions.push(Box::new(instr.parse()?))
        }
        Ok(SyntaxTreeNode::new(
            Token::new_without_attribute(TokenName::Semicolon),
            None,
            parsed_instructions
        ))
    }
}

