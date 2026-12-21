use std::ffi::OsStr;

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
    fn get_tokens(&mut self) -> Vec<String> {
        // Figure out how to take a scheme file and turn it into a token stream
        todo!()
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
    // use super::*;
}
