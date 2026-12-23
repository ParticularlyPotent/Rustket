pub mod evaluator;
pub mod file_streamer;
pub mod repl;
pub mod repl_streamer;
pub mod rfile;
pub mod scheme_streamer;
pub mod std_functions;
pub mod syntax_tree;

type Evaluation = Result<String, String>;

type Function = fn(&[String]) -> Evaluation;

const OPENING_SYMBOLS: [char; 2] = ['(', '['];
const CLOSING_SYMBOLS: [char; 2] = [')', ']'];
