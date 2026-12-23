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
        Self {
            path,
            contents: Vec::new(),
        }
    }
}

impl<'a> Stream for FileStreamer<'a> {
    fn get_tokens(&mut self) -> &mut Vec<String> {
        // Figure out how to take a scheme file and turn it into a token stream
        match File::open(self.path) {
            Ok(file) => {
                let mut file_contents = String::new();
                match BufReader::new(file).read_to_string(&mut file_contents) {
                    Ok(_) => {
                        self.contents = Self::tokenize(&file_contents);
                        &mut self.contents
                    }
                    Err(error) => {
                        eprintln!("Error when reading file: {}", error);
                        self.contents = Vec::new();
                        &mut self.contents
                    }
                }
            }
            Err(error) => {
                eprintln!("Failed to open file: {}", error);
                self.contents = Vec::new();
                &mut self.contents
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
        let mut streamer = FileStreamer::new(&OsStr::new("tests/basic_addition_test"));
        let tokens = streamer.get_tokens();

        assert_eq!(*tokens, vec!["(", "+", "3", "2", ")"]);
    }

    #[test]
    fn basic_multiline_problem_test() {
        let mut streamer = FileStreamer::new(&OsStr::new("tests/basic_multiline_problem_test"));
        let tokens = streamer.get_tokens();

        assert_eq!(*tokens, vec!["(", "+", "2", "(", "*", "2", "3", ")", ")"]);
    }

    #[test]
    fn excessive_whitespace_test() {
        let mut streamer = FileStreamer::new(&OsStr::new("tests/excessive_whitespace_test"));
        let tokens = streamer.get_tokens();

        assert_eq!(*tokens, vec!["(", "equal?", "2", "2", ")"]);
    }

    #[test]
    fn multi_problem_test() {
        let mut streamer = FileStreamer::new(&OsStr::new("tests/multi_problem_test"));
        let tokens = streamer.get_tokens();

        assert_eq!(
            *tokens,
            vec!["(", "+", "3", "2", ")", "(", "+", "2", "3", ")"]
        );
    }

    #[test]
    fn empty_test() {
        let mut streamer = FileStreamer::new(&OsStr::new("tests/empty"));
        let tokens = streamer.get_tokens();

        assert_eq!(*tokens, Vec::<String>::new());
    }
}
