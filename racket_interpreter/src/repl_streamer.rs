use std::io;

use crate::scheme_streamer::Stream;

/// Get scheme source code from user input.
pub struct ReplStreamer {
    contents: Vec<String>,
}

impl ReplStreamer {
    pub fn new() -> Self {
        Self {
            contents: Vec::new(),
        }
    }
}

impl Stream for ReplStreamer {
    fn get_tokens(&mut self) -> &mut Vec<String> {
        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).unwrap();
        self.contents = Self::tokenize(&user_input);
        &mut self.contents
    }
}

impl Iterator for ReplStreamer {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        self.contents.pop()
    }
}

#[cfg(test)]
mod file_streamer_tests {
    // use super::*;
}
