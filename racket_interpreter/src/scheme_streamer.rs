use std::os::raw;

use crate::file_streamer::FileStreamer;
use crate::repl_streamer::ReplStreamer;

/// Choose between a choice of streams for sourcing a token stream.
pub enum StreamType<'a> {
    ReplStream(ReplStreamer),
    FileStream(FileStreamer<'a>),
}

impl<'a> Stream for StreamType<'a> {
    /// Get a token stream from a type of stream.
    fn get_tokens(&mut self) -> &Vec<String> {
        match self {
            Self::FileStream(file_streamer) => file_streamer.get_tokens(),
            Self::ReplStream(repl_streamer) => repl_streamer.get_tokens(),
        }
    }
}

/// Contractually ensure that a token stream can be obtained from a simple call.
pub trait Stream {
    fn get_tokens(&mut self) -> &Vec<String>;

    fn tokenize(raw_stream: &str) -> Vec<String> {
        let mut token_stream = vec![];

        let mut characters = raw_stream.chars().peekable();

        while let Some(character) = characters.next() {
            match character {
                // Anything that should be separated immediately
                '(' | '[' | ')' | ']' | '\'' => token_stream.push(character.to_string()),

                // Needs to be enclosed and included
                '"' => {
                    let mut string_token = character.to_string();
                    while let Some(string_character) = characters.next() {
                        string_token.push(string_character);
                        if string_character == character {
                            break;
                        }
                    }
                    token_stream.push(string_token);
                }

                // Whitespace
                ' ' | '\n' | '\t' => (),

                // Any other atoms
                _ => {
                    let mut total_atom = character.to_string();
                    while let Some(atom_character) = characters.peek() {
                        match atom_character {
                            // "How do we know that's the end of the atom?"
                            ' ' | '\t' | '\n' => break,
                            '(' | '[' | ')' | ']' => {
                                break;
                            }

                            // We already checked that Some() atom exists.
                            // Therefore this unwrap() is infalliable.
                            _ => total_atom.push(characters.next().unwrap()),
                        }
                    }
                    token_stream.push(total_atom);
                }
            }
        }

        token_stream
    }
}

#[cfg(test)]
mod scheme_streamer_tests {
    use super::*;

    #[test]
    fn test() {
        let test_string = "(+ (* 2 3) (- 3 2))";
        // let test_string = "(+ 2 3)";
        println!("{:?}", FileStreamer::tokenize(test_string));
    }

    fn test_all_streams(test_string: &str, expected_result: Vec<&str>) {
        assert_eq!(ReplStreamer::tokenize(test_string), expected_result);
        assert_eq!(FileStreamer::tokenize(test_string), expected_result);
    }

    #[test]
    fn tokenizes_basic_addition() {
        let test_string = "(+ 2 3)";
        let expected_result = vec!["(", "+", "2", "3", ")"];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_spaced_additions() {
        let test_string = "(+ (+ 5 9) (+ 5 9))";
        let expected_result = vec![
            "(", "+", "(", "+", "5", "9", ")", "(", "+", "5", "9", ")", ")",
        ];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_unspaced_additions() {
        let test_string = "(+ (+ 5 9)(+ 5 9))";
        let expected_result = vec![
            "(", "+", "(", "+", "5", "9", ")", "(", "+", "5", "9", ")", ")",
        ];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_hello() {
        let test_string = "(println 'hello)";
        let expected_result = vec!["(", "println", "'", "hello", ")"];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_hello_world() {
        let test_string = "(println \"hello world \")";
        let expected_result = vec!["(", "println", "\"hello world \"", ")"];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_excessive_spaces() {
        let test_string = " (     +          (            *  2  3)   2              )  ";
        let expected_result = vec!["(", "+", "(", "*", "2", "3", ")", "2", ")"];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_let_statement() {
        let test_string = "(let ([x 7]) (+ x x))";
        let expected_result = vec![
            "(", "let", "(", "[", "x", "7", "]", ")", "(", "+", "x", "x", ")", ")",
        ];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_basic_define_statement() {
        let test_string = "(define x 7)";
        let expected_result = vec!["(", "define", "x", "7", ")"];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_procedural_define_statment() {
        let test_string = "(define (f x) (+ x 1))";
        let expected_result = vec![
            "(", "define", "(", "f", "x", ")", "(", "+", "x", "1", ")", ")",
        ];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_square_bracket_define_statement() {
        let test_string = "(define ((f x) [y 20])";
        let expected_result = vec![
            "(", "define", "(", "(", "f", "x", ")", "[", "y", "20", "]", ")",
        ];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_complex_macro() {
        let test_string = "(define-syntax (bar syntax-object) (syntax-case syntax-object () ((_ a ...) #'(printf \"~a\\n\" (list a ...)))))";
        let expected_result = vec![
            "(",
            "define-syntax",
            "(",
            "bar",
            "syntax-object",
            ")",
            "(",
            "syntax-case",
            "syntax-object",
            "(",
            ")",
            "(",
            "(",
            "_",
            "a",
            "...",
            ")",
            "#'",
            "(",
            "printf",
            "\"~a\\n\"",
            "(",
            "list",
            "a",
            "...",
            ")",
            ")",
            ")",
            ")",
            ")",
        ];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_huh() {
        let test_string = "(equal? 2 3)";
        let expected_result = vec!["(", "equal?", "2", "3", ")"];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_lambda() {
        let test_string = "((lambda (x) x)";
        let expected_result = vec!["(", "(", "lambda", "(", "x", ")", "x", ")"];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_lambda_with_lambda_character() {
        let test_string = "((λ (x) x)";
        let expected_result = vec!["(", "(", "λ", "(", "x", ")", "x", ")"];

        test_all_streams(test_string, expected_result);
    }

    #[test]
    fn tokenizes_newline() {
        let test_string = "(define (f x)\n(+ x 1))";
        let expected_result = vec![
            "(", "define", "(", "f", "x", ")", "(", "+", "x", "1", ")", ")",
        ];

        test_all_streams(test_string, expected_result);
    }
}
