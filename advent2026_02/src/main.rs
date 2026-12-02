use adventlib::*;

fn process_part1(filename: &str, verbose: bool) {
    let lines = match read_file_lines(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    println!("Processing contents of {}", filename);

    let mut index_map = [0usize; 26];
    index_map['r' as usize - 'a' as usize] = 0;
    index_map['o' as usize - 'a' as usize] = 1;
    index_map['y' as usize - 'a' as usize] = 2;
    index_map['g' as usize - 'a' as usize] = 3;
    index_map['b' as usize - 'a' as usize] = 4;
    index_map['v' as usize - 'a' as usize] = 5;

    for line in lines {
        if verbose {
            println!("  Processing line: {line}");
        }
        let mut curr_index = 0usize;
        let mut total_steps = 0usize;
        for instruction in line.chars() {
            let next_index = index_map[instruction as usize - 'a' as usize];
            let step = if next_index <= curr_index { next_index + 6 - curr_index } else { next_index - curr_index };
            curr_index = next_index;

            if verbose {
                println!("    Stepping to next '{instruction}', total_steps = {total_steps} + {step} = {}", total_steps + step);
            }

            total_steps += step;
        }

        println!("    Total steps = {total_steps}");
    }
}

fn process_part2(filename: &str, verbose: bool) {
    let lines = match read_file_lines(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    println!("Processing contents of {}", filename);

    for line in lines {
        if verbose {
            println!("  Processing line: {line}");
        }

        let char_seq = "roygbv";
        let mut index_count_map = [0usize; 6];
        {
            let mut char_index_map = [0usize; 26];
            for (index, ch) in char_seq.chars().enumerate() {
                char_index_map[ch as usize - 'a' as usize] = index;
            }

            for ch in line.chars() {
                let index = char_index_map[ch as usize - 'a' as usize];
                index_count_map[index] += 1;
            }
        }
        let mut total_count = line.len();

        let mut curr_index = 0usize;
        let mut total_steps = 0usize;

        while total_count > 0 {
            let mut next_index = curr_index;
            for _diff in 0..6 {
                if index_count_map[next_index] > 0 {
                    let step = if next_index <= curr_index { next_index + 6 - curr_index } else { next_index - curr_index };

                    if verbose {
                        println!("    Stepping to '{}', total_steps = {} + {} = {}", char_seq.as_bytes()[next_index] as char, total_steps, step, total_steps + step);
                    }

                    total_steps += step;
                    index_count_map[next_index] -= 1;
                    total_count -= 1;
                    curr_index = next_index;
                    break;
                }

                if next_index == 0 {
                    next_index = 5;
                } else {
                    next_index -= 1;
                }
            }
        }

        println!("    Total steps = {total_steps}");
    }
}

fn main() {
    process_part1("Example1.txt", true);
    process_part1("Input.txt", false);
    process_part2("Example2.txt", true);
    process_part2("Input.txt", false);
}
