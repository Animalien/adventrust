use std::fs::read_to_string;
use std::io::Result;
use std::iter::Iterator;
use std::string::String;

pub fn read_file_lines(filename: &str) -> Result<Vec<String>> {
    Ok(read_to_string(filename)?.lines().map(String::from).collect())
}

pub fn maxed_string(in_string: &str, max_len: usize) -> String {
    let mut out_string: String;
    if in_string.len() > max_len {
        out_string = (&in_string[..max_len]).to_string();
        out_string += "...";
    } else {
        out_string = in_string.to_string();
    }

    out_string
}

pub fn set_string_to_u(s: &mut String, mut u: usize, radix: usize) {
    assert!(radix <= 10);   //todo: make this work with hex

    s.clear();
    if u == 0 {
        s.push('0');
        return;
    }

    while u > 0 {
        let digit = u % radix;
        u /= radix;

        s.push(('0' as u8 + digit as u8) as char);
    }

    unsafe {
        s.as_bytes_mut().reverse();
    }
}

pub fn replace_ascii_chars(s: &mut String, replace_this: char, with_this: char) {
    unsafe {
        for b in s.as_bytes_mut() {
            if *b == replace_this as u8 {
                *b = with_this as u8;
            }
        }
    }
}

// Note: This cannot be a true Rust Iterator, because "generic associated types" have not been fixed/finished in Rust
//          But the way it works is exactly how I want it to work, and I'd rather not do backflips to force it into
//          an actual Iterator structure (which would require the client code to maintain multiple separate pieces).
pub struct ComboIterator {
    pub choices: usize,
    pub selections: usize,
    curr_combo: Vec<usize>,
    just_starting: bool,
    rolled_over: bool,
}

impl ComboIterator {
    pub fn with_capacity(capacity: usize) -> Self {
        ComboIterator {
            choices: 0,
            selections: 0,
            curr_combo: Vec::<usize>::with_capacity(capacity),
            just_starting: true,
            rolled_over: false,
        }
    }
    pub fn new(choices: usize, selections: usize, capacity: Option<usize>) -> Self {
        let mut iter = ComboIterator {
            choices,
            selections,
            curr_combo: vec![0usize; selections],
            just_starting: true,
            rolled_over: false,
        };
        if let Some(capacity) = capacity {
            iter.curr_combo.reserve(capacity);
        }
        iter
    }

    pub fn reset(&mut self, choices: usize, selections: usize) {
        self.choices = choices;
        self.selections = selections;
        self.curr_combo.resize(selections, 0usize);
        self.just_starting = true;
        self.rolled_over = false;
    }

    pub fn next(&mut self) -> Option<&Vec<usize>> {
        if self.just_starting {
            self.just_starting = false;
            return Some(&self.curr_combo);
        }
        if self.rolled_over {
            return None;
        }

        for curr in &mut self.curr_combo {
            *curr += 1;
            if *curr < self.choices {
                return Some(&self.curr_combo);
            }

            *curr = 0;
        }

        self.rolled_over = true;
        None
    }
}
