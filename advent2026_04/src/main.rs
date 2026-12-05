use adventlib::*;

fn process(filename: &str, one_giant_barcode: bool, verbose: bool) {
    let mut lines = match read_file_lines(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    if one_giant_barcode {
        lines = vec![lines.concat()];
    }

    println!("Processing contents of {}", filename);
    
    let mut total_num_instructions = 0usize;
    for line in &lines {
        if verbose {
            println!("  Processing line {line}");
        }
        let mut found_seq = false;
        'num_loop: for num in 1..line.len() {
            if verbose {
                println!("    Testing num {num}");
            }
            for start_index in 0..num {
                let mut saw_byte = Option::<u8>::None;
                let mut index = start_index;
                while index < line.len() {
                    let line_byte = line.as_bytes()[index];
                    if line_byte != b'?' && (saw_byte.is_none() || saw_byte.unwrap() != line_byte) {
                        if saw_byte.is_some() {
                            if verbose {
                                println!("      Found clashing bytes ('line_byte {}' vs saw_byte '{}') at index {index}, therefore num {num} is invalid", line_byte, saw_byte.unwrap() as char);
                            }
                            continue 'num_loop;
                        }
                        saw_byte = Some(line_byte);
                    }

                    index += num;
                }
            }

            if verbose {
                println!("    Found sequence that works, num = {num}; total instructions = {total_num_instructions} + {num} = {}", total_num_instructions + num);
            }

            total_num_instructions += num;
            found_seq = true;
            break;
        }
        if !found_seq {
            if verbose {
                println!("    Found sequence that works, num = {}; total instructions = {total_num_instructions} + {} = {}", line.len(), line.len(), total_num_instructions + line.len());
            }

            total_num_instructions += line.len();
        }
    }

    println!("  Total num instructions = {total_num_instructions}");
}

fn main() {
    process("Example1.txt", false, true);
    process("Input.txt", false, false);
    process("Example2.txt", true, true);
    process("Input.txt", true, false);
}
