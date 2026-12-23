use std::io;
use std::io::Write;

use crate::evaluator::Evaluator;
use crate::repl_streamer::ReplStreamer;
use crate::scheme_streamer::Stream;
use crate::syntax_tree::SyntaxTree;
use crate::{CLOSING_SYMBOLS, OPENING_SYMBOLS};

/// Start the user interface (repl) that will prompt the user to begin coding.
pub fn start_repl() {
    let mut user_input = String::new();
    let command_prompt = String::from("Rustket> ");
    let missing_parens_prompt = "... ";
    let mut streamer = ReplStreamer::new();
    let mut evaluator = Evaluator::new();

    loop {
        user_input.clear();

        print!("{}", command_prompt);
        io::stdout().flush().unwrap();

        let token_stream = streamer.get_tokens();

        while check_matching_parentheses(token_stream) > 0 {
            user_input.clear();

            print!("{}", missing_parens_prompt);
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut user_input).unwrap();

            let mut new_tokens = ReplStreamer::tokenize(&user_input.trim());
            token_stream.append(&mut new_tokens);
        }

        match SyntaxTree::new(token_stream.clone()) {
            Ok(tree) => match evaluator.evaluate(&tree) {
                Ok(result) => {
                    println!("{}", result);
                }
                Err(error) => {
                    eprintln!("{}", error);
                }
            },
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }
}

/// Compare the amount of opening parentheses with the number of closing ones.
/// A perfect match would be 0. Extra opening parentheses is >0 while extra closing ones is <0.
fn check_matching_parentheses(token_stream: &Vec<String>) -> i32 {
    let mut opening_symbol_count = 0;
    let mut closing_symbol_count = 0;

    for token in token_stream.iter() {
        if token.len() == 1 {
            if OPENING_SYMBOLS.contains(&token.chars().next().unwrap_or('\0')) {
                opening_symbol_count += 1;
            } else if CLOSING_SYMBOLS.contains(&token.chars().next().unwrap_or('\0')) {
                closing_symbol_count += 1;
            }
        }
    }

    opening_symbol_count - closing_symbol_count
}
