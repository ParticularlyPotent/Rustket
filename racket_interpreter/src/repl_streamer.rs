use std::io;

use crate::scheme_streamer::Stream;

/// Get scheme source code from user input.
pub struct ReplStreamer {
    contents: Vec<String>,
}

impl ReplStreamer {
    pub fn new() -> Self {
        // Stub code, implement reading and getting tokens (string) into a collection (vec).
        Self {
            contents: Vec::new(),
        }
    }
}

impl Stream for ReplStreamer {
    fn get_tokens(&mut self) -> &Vec<String> {
        // Figure out how to take a file's text and make a token stream out of it.
        // io::stdin().read_line(buf)
        todo!();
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
