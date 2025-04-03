

use crate::token::Token;
use crate::token::all_tokens::{TokenName, TokenAttribute, ComparisonTokenAttribute};
use crate::constants::*;
use crate::string::CharString;
use crate::exception::compile_lexical_error;


pub fn scan(text: &String) -> Result<Vec<Token>, String> {
    let mut source_string: CharString = CharString::from(text.clone());
    source_string.push('$');
    let length = source_string.len();
    if length == 0 { return Ok(Vec::new()) }
    let mut lexeme_begin = 0usize;
    let mut state: usize = 0;

    let mut tokens: Vec<Token> = Vec::new();

    let single_char_tokens = vec![
        (SEMICOLON, TokenName::Semicolon),
        (MATH_PLUS, TokenName::MathPlus),
        (MATH_MINUS, TokenName::MathMinus),
        (MATH_MULTIPLICATION, TokenName::MathMultiplication),
        (MATH_DIVISION, TokenName::MathDivision),
        (MATH_POWER, TokenName::MathPower),
        (LEFT_BRACE, TokenName::LeftBrace),
        (RIGTH_BRACE, TokenName::RightBrace),
        (LEFT_BRACKET, TokenName::LeftBracket),
        (RIGHT_BRACKET, TokenName::RightBracket),
        (COMMA, TokenName::Comma)
    ];

    while let Some(next_ch) = source_string.next() {
        match state { // any token
            0 => { // begin of lexeme
                if next_ch.is_alphabetic() || next_ch == '_' {
                    state = 1
                } else if next_ch.is_numeric() {
                    state = 3
                } else if next_ch == SEMICOLON.chars().next().unwrap() {
                    tokens.push(Token::new_without_attribute(TokenName::Semicolon));
                    lexeme_begin = source_string.ptr() 
                } else if next_ch == ASSIGN.chars().next().unwrap() {
                    state = 2
                } else if next_ch == SPACE {
                    lexeme_begin = source_string.ptr() + 1;
                    continue
                }  else if next_ch == '<' || next_ch == '>' {
                    state = 6
                } else if next_ch == '!' {
                    state = 7
                } else if next_ch == '"' {
                    state = 8
                } else {
                    for (ch, token_name) in &single_char_tokens {
                        if next_ch == ch.chars().next().unwrap() {
                            tokens.push(Token::new_without_attribute(*token_name));
                            lexeme_begin += 1;
                            break
                        }
                    };
                }
            }
            1 => { // scanning for id
                if next_ch.is_alphanumeric() || next_ch == '_' {
                    continue; // state = 1
                } else {
                    let id_name = source_string.slice_to_ptr(lexeme_begin).unwrap();
                    let token = Token::new_id(&String::from(id_name));
                    tokens.push(token);
                    lexeme_begin = source_string.ptr();
                    let _ = source_string.rollback();
                    state = 0
                }
            }
            2 => { // assign or equals
                match next_ch {
                    '=' => {
                        tokens.push(Token::new_comparison(ComparisonTokenAttribute::EQ));
                        state = 0;
                        lexeme_begin = source_string.ptr()
                    }
                    _ => {
                        tokens.push(Token::new_without_attribute(TokenName::Assign));
                        lexeme_begin = source_string.ptr();
                        let _ = source_string.rollback();
                        state = 0;
                    }
                }
            }
            3 => { // number
                if next_ch.is_numeric() { continue }
                if next_ch == '.' {
                    state = 4
                } else if next_ch.is_alphabetic() {
                    let lexeme = source_string.slice(lexeme_begin, source_string.ptr()+1).unwrap();
                    return Err(compile_lexical_error(&format!("Ошибка в написании числа рядом с `{}`", String::from(lexeme)))); // lexical error
                } else {
                    state = 0;
                    let lexeme = source_string.slice_to_ptr(lexeme_begin).unwrap();
                    lexeme_begin = source_string.ptr();
                    let _ = source_string.rollback();
                    tokens.push(parse_token(&String::from(lexeme)).unwrap())
                }
            }
            4 => { // after-dot part of number
                if next_ch.is_numeric() {
                    continue;
                } else if next_ch == 'e' {
                    state = 5
                } else if next_ch.is_alphabetic() {
                    let lexeme = source_string.slice_to_ptr(lexeme_begin).unwrap();
                    return Err(compile_lexical_error(&format!("Ошибка в написании числа рядом с `{}`", String::from(lexeme)))); // lexical error
                } else {
                    state = 0;
                    let lexeme = source_string.slice_to_ptr(lexeme_begin).unwrap();
                    lexeme_begin = source_string.ptr();
                    let _ = source_string.rollback();
                    tokens.push(parse_token(&String::from(lexeme)).unwrap())
                }
            }
            5 => { // after E part of number
                if next_ch.is_numeric() { continue }
                if next_ch.is_alphabetic() {
                    let lexeme = source_string.slice_to_ptr(lexeme_begin).unwrap();
                    return Err(compile_lexical_error(&format!("Ошибка в написании числа рядом с `{}`", String::from(lexeme)))); // lexical error
                } else {
                    state = 0;
                    let lexeme = source_string.slice_to_ptr(lexeme_begin).unwrap();
                    lexeme_begin = source_string.ptr();
                    let _ = source_string.rollback();
                    tokens.push(parse_token(&String::from(lexeme)).unwrap())
                }
            }
            6 => { // < or >
                if next_ch == '=' {
                    let lexeme = source_string.slice(lexeme_begin, source_string.ptr()+1).unwrap();
                    tokens.push(parse_token(&String::from(lexeme)).unwrap());
                    lexeme_begin = source_string.ptr() + 1;
                    state = 0
                } else {
                    let lexeme = source_string.slice_to_ptr(lexeme_begin).unwrap();
                    tokens.push(parse_token(&String::from(lexeme)).unwrap());
                    lexeme_begin = source_string.ptr();
                    let _ = source_string.rollback();
                    state = 0
                }
            }
            7 => { // !
                if next_ch == '=' {
                    let lexeme = source_string.slice(lexeme_begin, source_string.ptr()+1).unwrap();
                    tokens.push(parse_token(&String::from(lexeme)).unwrap());
                    lexeme_begin = source_string.ptr() + 1;
                    state = 0
                } else {
                    return Err(compile_lexical_error("`!` может стоять только в операторе `!=`")); // lexical error
                }
            }
            8 => {
                if next_ch == '"' {
                    let string_lexeme = String::from(source_string.slice(lexeme_begin, source_string.ptr()+1).unwrap());
                    tokens.push(parse_token(&string_lexeme).unwrap());
                    lexeme_begin = source_string.ptr() + 1;
                    state = 0
                }
            }

            _ => return Err(compile_lexical_error("Неизвестная ошибка")), // unexpected state
        }
    };
    // replace keywords
    for token in &mut tokens {
        if token.name == TokenName::Id {
            if let TokenAttribute::StringLiteral(name) = &token.attribute {
                if let Some(another_token) = parse_token(&name) {
                    if another_token != *token {
                        *token = another_token
                    }
                }
            }
        }
    }
    Ok(tokens)
}



fn is_str_id(lexeme: &str) -> bool {
    if !lexeme.starts_with(|c: char| c.is_alphabetic()) {
        return false
    }
    for ch in lexeme.chars() {
        if !ch.is_alphanumeric() {
            return false
        }
    }
    true
}


fn parse_token(lexeme: &str) -> Option<Token> {
    use TokenName::*;
    use ComparisonTokenAttribute::*;

    match lexeme {
        SEMICOLON           => Some(Token::new_without_attribute(Semicolon)),
        COMMA               => Some(Token::new_without_attribute(Comma)),
        LEFT_BRACE          => Some(Token::new_without_attribute(LeftBrace)),
        RIGTH_BRACE         => Some(Token::new_without_attribute(RightBrace)),
        LEFT_BRACKET        => Some(Token::new_without_attribute(LeftBracket)),
        RIGHT_BRACKET       => Some(Token::new_without_attribute(RightBracket)),

        COMP_LE             => Some(Token::new_comparison(LE)),
        COMP_LT             => Some(Token::new_comparison(LT)),
        COMP_GT             => Some(Token::new_comparison(GT)),
        COMP_GE             => Some(Token::new_comparison(GE)),
        COMP_EQ             => Some(Token::new_comparison(EQ)),
        COMP_NE             => Some(Token::new_comparison(NE)),

        MATH_PLUS           => Some(Token::new_without_attribute(MathPlus)),
        MATH_MINUS          => Some(Token::new_without_attribute(MathMinus)),
        MATH_MULTIPLICATION => Some(Token::new_without_attribute(MathMultiplication)),
        MATH_DIVISION       => Some(Token::new_without_attribute(MathDivision)),
        MATH_POWER          => Some(Token::new_without_attribute(MathPower)),

        IF                  => Some(Token::new_without_attribute(If)),
        THEN                => Some(Token::new_without_attribute(Then)),
        ELSE                => Some(Token::new_without_attribute(Else)),
        AND                 => Some(Token::new_without_attribute(And)),
        OR                  => Some(Token::new_without_attribute(Or)),
        NOT                 => Some(Token::new_without_attribute(Not)),
        TRUE                => Some(Token::new_without_attribute(True)),
        FALSE               => Some(Token::new_without_attribute(False)),
        
        ASSIGN              => Some(Token::new_without_attribute(Assign)),
        DECLARE             => Some(Token::new_without_attribute(Declare)),
        REPEAT              => Some(Token::new_without_attribute(Repeat)),
        TIMES               => Some(Token::new_without_attribute(Times)),
        BREAK               => Some(Token::new_without_attribute(Break)),
        PRINT               => Some(Token::new_without_attribute(Print)),
        INPUT               => Some(Token::new_without_attribute(Input)),
        RETURN              => Some(Token::new_without_attribute(Return)),
        _ => {
            if let Ok(num) = lexeme.parse::<f64>() {
                return Some(Token::new_num(num))
            } else if is_str_id(lexeme) {
                return Some(Token::new_id(lexeme))
            } else if lexeme.starts_with(STRING_LITERAL) && lexeme.ends_with(STRING_LITERAL) {
                Some(Token::new_string(
                    unwrap_string(&lexeme)
                    .unwrap()
                    )
                )
            } else { None }
        }
    }
}

pub fn unwrap_string(text: &str) -> Result<&str, String> {
    if text.starts_with(STRING_LITERAL) && text.ends_with(STRING_LITERAL) {
        Ok(
            text.strip_prefix(STRING_LITERAL)
            .unwrap()
            .strip_suffix(STRING_LITERAL)
            .unwrap()
        )
    } else {
        Err(format!("text '{text}' is not quoted"))
    }
}



// #[cfg(test)]
// mod tests {

//     use super::*;

//     #[test]
//     fn test_parse_token() {
//         assert_eq!(parse_token("пусть").unwrap(), Token::new_without_attribute(TokenName::Declare));
//         assert_eq!(parse_token("пусьт").unwrap(), Token::new_id("пусьт"));
//         assert_eq!(parse_token(";").unwrap(), Token::new_without_attribute(TokenName::Semicolon));
//         assert_eq!(parse_token(">=").unwrap(), Token::new(TokenName::Comparison, TokenAttribute::ComparisonAttribute(ComparisonTokenAttribute::GE)));
//         assert_eq!(parse_token("124").unwrap(), Token::new_num(124.0));
//         assert_eq!(parse_token("0.51").unwrap(), Token::new_num(0.51));
//         assert_eq!(parse_token("\"stringgg\"").unwrap(), Token::new_string("stringgg"));
        
//     }

//     #[test]
//     fn test_lexer() {
//         let source_code = "пусть x=3; пусть y = 5.8; x = y + x; если x > y {x = 0} иначе {y = 0}".to_string();
//         let mut stmts = source_code.split(";");
//         fn token_x() -> Token { Token::new(TokenName::Id, TokenAttribute::StringLiteral("x".to_string())) }
//         fn token_y() -> Token { Token::new(TokenName::Id, TokenAttribute::StringLiteral("y".to_string())) }
//         // fn token_semicolon() -> Token { Token::new_without_attribute(TokenName::Semicolon) }
        
//         assert_eq!(scan(&stmts.next().unwrap().to_string()).unwrap(), vec![
//             Token::new_without_attribute(TokenName::Declare),
//             token_x(),
//             Token::new_without_attribute(TokenName::Assign),
//             Token::new(TokenName::Number,TokenAttribute::Numeric(3.0)),
//         ]);
//         assert_eq!(scan(&stmts.next().unwrap().to_string()).unwrap(), vec![
//             Token::new_without_attribute(TokenName::Declare),
//             token_y(),
//             Token::new_without_attribute(TokenName::Assign),
//             Token::new(TokenName::Number,TokenAttribute::Numeric(5.8)),
//         ]);
//         assert_eq!(scan(&stmts.next().unwrap().to_string()).unwrap(), vec![
//             token_x(),
//             Token::new_without_attribute(TokenName::Assign),
//             token_y(),
//             Token::new_without_attribute(TokenName::MathPlus),
//             token_x(),
//         ]);
//         assert_eq!(scan(&stmts.next().unwrap().to_string()).unwrap(), vec![
//             Token::new_without_attribute(TokenName::If),
//             token_x(),
//             Token::new_comparison(ComparisonTokenAttribute::GT),
//             token_y(),
//             Token::new_without_attribute(TokenName::LeftBrace),
//             token_x(),
//             Token::new_without_attribute(TokenName::Assign),
//             Token::new_num(0.0),
//             Token::new_without_attribute(TokenName::RightBrace),
//             Token::new_without_attribute(TokenName::Else),
//             Token::new_without_attribute(TokenName::LeftBrace),
//             token_y(),
//             Token::new_without_attribute(TokenName::Assign),
//             Token::new_num(0.0),
//             Token::new_without_attribute(TokenName::RightBrace)
//         ]);
        
//     }

//     #[test]
//     fn test_lexer_2() {
//         use TokenName::*;
//         let stmts_and_tokens = vec![
//             (
//                 "x = x + y * 5",
//                 vec![
//                     Token::new_id("x"),
//                     Token::new_without_attribute(Assign),
//                     Token::new_id("x"),
//                     Token::new_without_attribute(MathPlus),
//                     Token::new_id("y"),
//                     Token::new_without_attribute(MathMultiplication),
//                     Token::new_num(5.0)
//                 ]
//             ),
//             (
//                 "x <= 6",
//                 vec![
//                     Token::new_id("x"),
//                     Token::new_comparison(ComparisonTokenAttribute::LE),
//                     Token::new_num(6.0)
//                 ]
//             ),
//             (
//                 "foo != bar",
//                 vec![
//                     Token::new_id("foo"),
//                     Token::new_comparison(ComparisonTokenAttribute::NE),
//                     Token::new_id("bar")
//                 ]
//             ),
//             (
//                 "y^5.02e8",
//                 vec![
//                     Token::new_id("y"),
//                     Token::new_without_attribute(MathPower),
//                     Token::new_num(5.02e8)
//                 ]
//             ),
//             (
//                 "переменная * 5 - f",
//                 vec![
//                     Token::new_id("переменная"),
//                     Token::new_without_attribute(MathMultiplication),
//                     Token::new_num(5.0),
//                     Token::new_without_attribute(MathMinus),
//                     Token::new_id("f")
//                 ]
//             ),
//             (
//                 "напечатать 5 + 5",
//                 vec![
//                     Token::new_without_attribute(Print),
//                     Token::new_num(5.0),
//                     Token::new_without_attribute(MathPlus),
//                     Token::new_num(5.0)
//                 ]
//             ),
//             (
//                 "ввести x, \"введите x\"",
//                 vec![
//                     Token::new_without_attribute(Input),
//                     Token::new_id("x"),
//                     Token::new_without_attribute(Comma),
//                     Token::new_string("введите x")
//                 ]
//             ),
//             (
//                 "пусть ананас = 0.68",
//                 vec![
//                     Token::new_without_attribute(Declare),
//                     Token::new_id("ананас"),
//                     Token::new_without_attribute(Assign),
//                     Token::new_num(0.68)
//                 ]
//             )
//         ];
//         for (stmt, tokens) in stmts_and_tokens {
//             assert_eq!(scan(&stmt.to_string()), tokens, "code: {stmt}")
//         }

//     }
// }
