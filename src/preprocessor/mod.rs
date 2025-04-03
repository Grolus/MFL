
use crate::constants::{COMMENT_PREFIX, STRING_LITERAL, NEW_LINE};
// const SPACE_CHARS: [char; 4] = [' ', '\n', '\r', '\t'];
use crate::constants::is_in_alphabet;


pub fn preprocess(source_text: &String) -> String {
    // delete unnecessary spaces, delete commentaries
    let mut text: String = source_text.clone();
    delete_incorect_symbols(&mut text);
    delete_commentaries(&mut text);
    delete_unnecessary_spaces(&mut text);
    text
}

fn delete_commentaries(text: &mut String) {
    let mut chars = text.chars();

    let mut text_without_comments = String::new();
    let mut writing = true;
    let mut ignoring = false;
    while let Some(char) = chars.next() {
        if writing {
            if !ignoring {
                if char == COMMENT_PREFIX {
                    writing = false;
                    continue
                } else if char == STRING_LITERAL {
                    ignoring = true
                }
            } else if char == STRING_LITERAL {
                ignoring = false
            }
            text_without_comments.push(char)
        } else if char == NEW_LINE {
            writing = true
        }
    }
    text.clone_from(&text_without_comments);
}

fn delete_unnecessary_spaces(text: &mut String) {
    let text_without_unnecessary_spaces = text
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    text.clone_from(&text_without_unnecessary_spaces);
}

fn delete_incorect_symbols(text: &mut String) {
    let text_chars = text.chars();
    let mut new_text = String::new();
    for char in text_chars {
        if is_in_alphabet(char) {
            new_text.push(char)
        }
    }
    text.clone_from(&new_text);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_delete_commentaries_and_spaces() {
        let mut text = "пусть x = 2; 
        x = 4; # перезаписали 
        y(x) = x^2  # парабола так называемая".to_string();
        let correct_answer: String = "пусть x = 2; x = 4; y(x) = x^2".to_string();
        delete_commentaries(&mut text);
        delete_unnecessary_spaces(&mut text);
        assert_eq!(text, correct_answer)
    }
    #[test]
    fn test_delete_commentaries_and_spaces_2() {
        let mut text = "пусть x=10;
x = x+1;    # коментарий вот такой вот

если x == 3 {
    x = y(x)
} иначе {
    x = 0
}".to_string();
        let answer: String = "пусть x=10; x = x+1; если x == 3 { x = y(x) } иначе { x = 0 }".to_string();
        delete_commentaries(&mut text);
        delete_unnecessary_spaces(&mut text);
        assert_eq!(text, answer);

    }
    #[test]
    fn test_preprocessor() {
        let mut text = "пусть x=10;
x = x+1;    # коментарий вот такой вот

если x == 3 {
    x = y(x)
} иначе {
    x = 0
}".to_string();
        let answer: String = "пусть x=10; x = x+1; если x == 3 { x = y(x) } иначе { x = 0 }".to_string();
        delete_incorect_symbols(&mut text);
        delete_commentaries(&mut text);
        delete_unnecessary_spaces(&mut text);
        assert_eq!(text, answer)
    }
    #[test]
    fn test_delete_incorrect_symbols() {
        let mut text = "пусть x = 5; 
        x = 6; #sdfklasd 
        если x < 5 {}".to_string();
        let correct_answer = text.clone();
        delete_incorect_symbols(&mut text);
        assert_eq!(text, correct_answer)
    }
}
