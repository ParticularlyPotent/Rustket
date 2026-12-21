use std::{
    ffi::OsStr,
    fs::File,
    io::{BufReader, Read},
};

use crate::scheme_streamer::Stream;

/// Get scheme code from a file.
pub struct FileStreamer<'a> {
    path: &'a OsStr,
    contents: Vec<String>,
}

impl<'a> FileStreamer<'a> {
    pub fn new(path: &'a OsStr) -> Self {
        // Stub code, implement reading and getting tokens (string) into a collection (vec).
        Self {
            path,
            contents: Vec::new(),
        }
    }
}

impl<'a> Stream for FileStreamer<'a> {
    fn get_tokens(&self) -> Vec<String> {
        // Figure out how to take a scheme file and turn it into a token stream
        match File::open(self.path) {
            Ok(file) => {
                let mut file_contents = String::new();
                match BufReader::new(file).read_to_string(&mut file_contents) {
                    Ok(_) => Self::tokenize(&file_contents),
                    Err(error) => {
                        eprintln!("Error when reading file: {}", error);
                        Vec::new()
                    }
                }
            }
            Err(error) => {
                eprintln!("Failed to open file: {}", error);
                Vec::new()
            }
        }
    }
}

impl<'a> Iterator for FileStreamer<'_> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        self.contents.pop()
    }
}

#[cfg(test)]
mod file_streamer_tests {
    use super::*;

    #[test]
    fn basic_addition_test() {
        let streamer = FileStreamer::new(&OsStr::new("tests/basic_addition_test"));
        let tokens = streamer.get_tokens();

        assert_eq!(tokens, vec!["(", "+", "3", "2", ")"]);
    }

    #[test]
    fn basic_multiline_problem_test() {
        let streamer = FileStreamer::new(&OsStr::new("tests/basic_multiline_problem_test"));
        let tokens = streamer.get_tokens();

        assert_eq!(tokens, vec!["(", "+", "2", "(", "*", "2", "3", ")", ")"]);
    }

    #[test]
    fn excessive_whitespace_test() {
        let streamer = FileStreamer::new(&OsStr::new("tests/excessive_whitespace_test"));
        let tokens = streamer.get_tokens();

        assert_eq!(tokens, vec!["(", "equal?", "2", "2", ")"]);
    }

    #[test]
    fn multi_problem_test() {
        let streamer = FileStreamer::new(&OsStr::new("tests/multi_problem_test"));
        let tokens = streamer.get_tokens();

        assert_eq!(
            tokens,
            vec!["(", "+", "3", "2", ")", "(", "+", "2", "3", ")"]
        );
    }

    #[test]
    fn empty_test() {
        let streamer = FileStreamer::new(&OsStr::new("tests/empty"));
        let tokens = streamer.get_tokens();

        assert_eq!(tokens, Vec::<String>::new());
    }
}
