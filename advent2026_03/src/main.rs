use adventlib::*;

fn process(filename: &str, include_rotated: bool, verbose: bool) {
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

        let num_rows = one_map.len() as isize;
        let num_columns = one_map[0].len() as isize;

        for y in 0..(num_rows-1) {
            for x in 0..(num_columns-1) {
                if one_map[y as usize].as_bytes()[x as usize] != b'#' {
                    continue;
                }

                if verbose {
                    println!("    {x},{y} has #");
                }

                let y_max = if include_rotated { num_columns } else { y + 1 };
                for yy in y..y_max {
                    for xx in (x+1)..num_columns {
                        let x_diff = xx - x;
                        let y_diff = yy - y;

                        let xxx = xx;
                        let yyy = yy;
                        if one_map[yyy as usize].as_bytes()[xxx as usize] != b'#' {
                            continue;
                        }

                        if verbose {
                            println!("    {xxx},{yyy} has #");
                        }

                        let xxx = xxx - y_diff;
                        let yyy = yyy + x_diff;
                        if xxx < 0 || xxx >= num_columns || 
                            yyy < 0 || yyy >= num_rows ||
                            one_map[yyy as usize].as_bytes()[xxx as usize] != b'#'
                        {
                            if verbose {
                                println!("    {xxx},{yyy} does not have #, so there is no square here");
                            }
                            continue;
                        }

                        if verbose {
                            println!("    {xxx},{yyy} has #");
                        }

                        let xxx = xxx - x_diff;
                        let yyy = yyy - y_diff;
                        if xxx < 0 || xxx >= num_columns || 
                            yyy < 0 || yyy >= num_rows ||
                            one_map[yyy as usize].as_bytes()[xxx as usize] != b'#'
                        {
                            if verbose {
                                println!("    {xxx},{yyy} does not have #, so there is no square here");
                            }
                            continue;
                        }

                        if verbose {
                            println!("    {xxx},{yyy} has #, so we found a square at {x},{y}");
                        }

                        num_squares += 1;
                    }
                }
            }
        }

        println!("    Map has a total of {num_squares} square(s)");
    }
}

fn main() {
    process("Examples1.txt", false, true);
    process("Input.txt", false, false);
    process("Examples2.txt", true, true);
    process("Input.txt", true, false);
}
