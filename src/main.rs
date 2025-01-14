use std::env;

use parser::part_of_code::PartOfCode;

pub mod parser;
pub mod preprocessor;
pub mod lexer;
pub mod exception;
mod run_code;
mod constants;
mod string;
mod token;

fn main() {
    let args = parse_args();
    if args.len() == 1 {
        println!("Язык MFL - консольный режим");
        let vars_table = run_code::setup_cli_mode();
        loop {
            // let _ = std::io::stdout().write(">>> \n".as_bytes());
            
            let mut instruction_text: String = String::new();
            if let Ok(_) = std::io::stdin().read_line(&mut instruction_text) {
                let instruction = parser::part_of_code::Instruction::new(lexer::scan(&instruction_text));
                match run_code::cli_run(instruction.parse(), &vars_table) {
                    run_code::RunPartOfCode::Number(num) => println!(">>> {}", num),
                    _ => ()
                }
            } else {

            };
        }
    } else {
        let path = args.get(1).unwrap();
        let src_code_text = read_file(path);
        run_code_from_file(src_code_text);
    }
}

fn run_code_from_file(src_code_text: String) {
    let preprocessed_text: String = preprocessor::preprocess(&src_code_text);
    // dbg!(&preprocessed_text);
    let tokens = lexer::scan(&preprocessed_text);
    // dbg!(&tokens);
    let ats = parser::parse(tokens);
    // dbg!(&ats);
    run_code::run_code(ats);
}

fn parse_args() -> Vec<String> {
    let args: Vec<String> = env::args().collect();
    args
}

fn read_file(path: &String) -> String {
    std::fs::read_to_string(path)
        .expect("File not found")
}


