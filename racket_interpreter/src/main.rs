use std::env;
use std::ffi::OsStr;
use std::process::ExitCode;

use racket_interpreter::evaluator::Evaluator;
use racket_interpreter::file_streamer::FileStreamer;
use racket_interpreter::repl::start_repl;
use racket_interpreter::rfile::run_file;
use racket_interpreter::scheme_streamer::{Stream, StreamType};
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
        // if file path is provided, run file
        (Some(file_path), None) => match run_file(&file_path) {
            Ok(_) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        // if more than one argument, error out
        (Some(_), Some(_)) => {
            eprintln!("Only one argument is allowed: racket_interpreter [file path]");
            ExitCode::FAILURE
        }
    }
}

// read a file and evaluate it once entered as a tree

/*
fn run_file(file_path: &OsStr) -> Result<(), String> {
    // load file into stream and create a syntax tree from it
    let mut stream = StreamType::FileStream(FileStreamer::new(file_path));
    let tree = SyntaxTree::new(stream.get_tokens())?;

    // call evaluate, placeholder needs return value handling
    // TODO
    let result = Evaluator::new().evaluate(&tree);
    match result {
        Ok(output) => {
            println!("{}", output);
            Ok(())
        }
        Err(error) => Err(error),
    }
}
*/
