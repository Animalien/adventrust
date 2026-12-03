use adventlib::*;

fn process(filename: &str, verbose: bool) {
    let lines = match read_file_lines(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    println!("Processing contents of {}", filename);

    let maps: Vec<Vec<String>> = lines
        .split(|s| s.is_empty())
        .map(|slice| slice.to_vec())
        .collect();

    for one_map in maps {
        if verbose {
            println!("  Map:");
            for row in &one_map {
                println!("    {row}");
            }
        }

        let mut num_squares = 0usize;

        let num_rows = one_map.len();
        let num_columns = one_map[0].len();

        for y in 0..(num_rows-1) {
            for x in 0..(num_columns-1) {
                if one_map[y].as_bytes()[x] != b'#' {
                    continue;
                }

                let num_rows_remaining = num_rows - y;
                let num_columns_remaining = num_columns - x;
                let max_square_size = num_rows_remaining.min(num_columns_remaining);

                for square_size in 2..=max_square_size {
                    let x_test = x + square_size - 1;
                    let y_test = y + square_size - 1;

                    if one_map[y].as_bytes()[x_test] != b'#' {
                        continue;
                    }

                    if one_map[y_test].as_bytes()[x] != b'#' {
                        continue;
                    }

                    if one_map[y_test].as_bytes()[x_test] != b'#' {
                        continue;
                    }

                    if verbose {
                        println!("    {x}, {y} has a size-{square_size} square, num_squares = {num_squares} + 1 = {}", num_squares + 1);
                    }

                    num_squares += 1;
                }
            }
        }

        println!("    Map has a total of {num_squares} square(s)");
    }
}

fn main() {
    process("Examples.txt", true);
    process("Input.txt", false);
}
