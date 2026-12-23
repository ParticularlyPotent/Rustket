use std::env;
use std::process::ExitCode;

use racket_interpreter::evaluator::Evaluator;
use racket_interpreter::file_streamer::FileStreamer;
use racket_interpreter::repl::start_repl;
use racket_interpreter::scheme_streamer::Stream;
use racket_interpreter::syntax_tree::SyntaxTree;

fn main() -> ExitCode {
    println!("Rustket 0.1.0");
    // Skip argv[0] (command name)
    // args_os handles file paths better than args
    let mut args = env::args_os().skip(1);

    // Take in command-line arguments to figure out if a file path or repl is needed
    // Decide which to use
    match (args.next(), args.next()) {
        // no arguments cargo run leads to repl loop
        (None, _) => {
            start_repl();
            ExitCode::SUCCESS
        }

        // One argument, treat as a file path
        (Some(file_path), None) => {
            let mut file_streamer = FileStreamer::new(&file_path);
            let tree = SyntaxTree::new(file_streamer.get_tokens().clone());
            match tree {
                Ok(tree) => {
                    let evaluator = Evaluator::new().evaluate(&tree);
                    match evaluator {
                        Ok(result) => {
                            println!("{}", result);
                            ExitCode::SUCCESS
                        }
                        Err(error) => {
                            eprintln!("{}", error);
                            ExitCode::FAILURE
                        }
                    }
                }
                Err(error) => {
                    eprintln!("Invalid syntax: {}", error);
                    ExitCode::FAILURE
                }
            }
        }

        // if more than one argument, error out
        (Some(_), Some(_)) => {
            eprintln!("Only one argument is allowed: racket_interpreter [file path]");
            ExitCode::FAILURE
        }
    }
}
