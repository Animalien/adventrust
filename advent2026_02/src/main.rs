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

fn main() {
    process("Example.txt", true);
    process("Input.txt", false);
}
