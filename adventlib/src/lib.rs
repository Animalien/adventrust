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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridTransform {
    // [x'] = [a  b  tx] [x]
    // [y'] = [c  d  ty] [y]
    //                   [1]
    // Here a, b, c, d are guaranteed to be in {-1, 0, 1}
    pub a: isize,
    pub b: isize,
    pub tx: isize,
    pub c: isize,
    pub d: isize,
    pub ty: isize,
}

impl GridTransform {
    /// Solves the exact integer grid transform from 3 non-collinear point pairs.
    /// Returns `None` if the points are collinear or do not form a valid orthogonal grid transform.
    pub fn from_3_points(src: [(isize, isize); 3], dst: [(isize, isize); 3]) -> Option<Self> {
        // Use i128 internally to eliminate any risk of multiplication overflow
        let (x1, y1) = (src[0].0 as i128, src[0].1 as i128);
        let (x2, y2) = (src[1].0 as i128, src[1].1 as i128);
        let (x3, y3) = (src[2].0 as i128, src[2].1 as i128);

        let (u1, v1) = (dst[0].0 as i128, dst[0].1 as i128);
        let (u2, v2) = (dst[1].0 as i128, dst[1].1 as i128);
        let (u3, v3) = (dst[2].0 as i128, dst[2].1 as i128);

        let det = x1 * (y2 - y3) - y1 * (x2 - x3) + (x2 * y3 - x3 * y2);
        if det == 0 {
            println!("Collinear points");
            return None;
        }

        // Helper to ensure exact integer division
        let div_exact = |num: i128| -> Option<isize> {
            if num % det == 0 {
                Some((num / det) as isize)
            } else {
                None
            }
        };

        let a = div_exact((y2 - y3) * u1 + (y3 - y1) * u2 + (y1 - y2) * u3)?;
        let b = div_exact((x3 - x2) * u1 + (x1 - x3) * u2 + (x2 - x1) * u3)?;
        let tx = div_exact(
            (x2 * y3 - x3 * y2) * u1 + (x3 * y1 - x1 * y3) * u2 + (x1 * y2 - x2 * y1) * u3,
        )?;

        let c = div_exact((y2 - y3) * v1 + (y3 - y1) * v2 + (y1 - y2) * v3)?;
        let d = div_exact((x3 - x2) * v1 + (x1 - x3) * v2 + (x2 - x1) * v3)?;
        let ty = div_exact(
            (x2 * y3 - x3 * y2) * v1 + (x3 * y1 - x1 * y3) * v2 + (x1 * y2 - x2 * y1) * v3,
        )?;

        // Verify the 2x2 submatrix is orthogonal (det is +1 for rotation, -1 for reflection)
        let rot_det = a * d - b * c;
        if rot_det.abs() != 1 || (a * a + b * b) != 1 || (c * c + d * d) != 1 {
            println!("Inputs had scaling, shear, or mismatched distances");
            return None;
        }

        Some(Self { a, b, tx, c, d, ty })
    }

    /// Applies the transform to a grid coordinate.
    pub fn transform(&self, p: (isize, isize)) -> (isize, isize) {
        (
            self.a * p.0 + self.b * p.1 + self.tx,
            self.c * p.0 + self.d * p.1 + self.ty,
        )
    }

    /// Computes the exact inverse transform.
    pub fn inverse(&self) -> Self {
        // For orthogonal matrices with det = ±1, inverse(R) = det * R^T
        let det = self.a * self.d - self.b * self.c;
        let inv_a = self.d * det;
        let inv_b = -self.b * det;
        let inv_c = -self.c * det;
        let inv_d = self.a * det;

        Self {
            a: inv_a,
            b: inv_b,
            tx: -(inv_a * self.tx + inv_b * self.ty),
            c: inv_c,
            d: inv_d,
            ty: -(inv_c * self.tx + inv_d * self.ty),
        }
    }
}
