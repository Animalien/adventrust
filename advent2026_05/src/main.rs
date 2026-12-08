use arrayvec::ArrayVec;
use std::collections::HashSet;
use std::fs::read_to_string;

use adventlib::*;


enum Strategy {
    ButtonSequenceLimit(usize),
    DigitLimit(u32),
}

enum Button {
    Number(u8),
    MulNumber(u8),
    DivNumber(u8),
    ReplaceNumber(u8, u8),
    Octal,
    Backspace,
}

fn apply_button_to_curr_display(curr_display: &mut usize, button: &Button, display_string_scratch: &mut String) {
    match button {
        Button::Number(num) => {
            if *curr_display == 0 {
                *curr_display = *num as usize;
            } else {
                *curr_display *= 10;
                *curr_display += *num as usize;
            };
        }
        Button::MulNumber(num) => {
            *curr_display *= *num as usize;
        },
        Button::DivNumber(num) => {
            *curr_display /= *num as usize;
        },
        Button::ReplaceNumber(replace_a, with_b) => {
            set_string_to_u(display_string_scratch, *curr_display, 10);
            replace_ascii_chars(display_string_scratch, (replace_a + '0' as u8) as char, (with_b + '0' as u8) as char);
            *curr_display = display_string_scratch.parse().unwrap();
        },
        Button::Octal => {
            set_string_to_u(display_string_scratch, *curr_display, 8);
            *curr_display = display_string_scratch.parse().unwrap();
        },
        Button::Backspace => {
            *curr_display /= 10;
        },
    }
}

type PossibleNumsArray = ArrayVec<usize, 32>;

fn reverse_apply_button_to_curr_display(curr_display: usize, max_value: usize, button: &Button, display_string_scratch: &mut String, indices_scratch: &mut Vec<usize>, possible_nums: &mut PossibleNumsArray, any_went_to_zero: &mut bool) {
    *any_went_to_zero = false;
    possible_nums.clear();
    match button {
        Button::Number(num) => {
            // is reversible only if the last digit is the number
            if curr_display % 10 == *num as usize {
                let new_num = curr_display / 10;
                if new_num == 0 {
                    *any_went_to_zero = true;
                } else {
                    possible_nums.push(new_num);
                }
            }
        }
        Button::MulNumber(num) => {
            // is reversible only if the display is divisible by the number
            if curr_display % (*num as usize) == 0 {
                let new_num = curr_display / (*num as usize);
                if new_num == 0 {
                    *any_went_to_zero = true;
                } else {
                    possible_nums.push(new_num);
                }
            }
        },
        Button::DivNumber(num) => {
            // is reversible (num-1)-fold because there may have been a thrown away remainder
            // another note: if this multiply overflows, we are in way too huge territory
            let first_display = curr_display * (*num as usize);
            if first_display <= max_value {
                if first_display == 0 {
                    *any_went_to_zero = true;
                } else {
                    for pn in 0..=((*num as usize) - 1) {
                        possible_nums.push(first_display + pn);
                    }
                }
            }
        },
        Button::ReplaceNumber(replace_a, with_b) => {
            // there can be multiple possibilities; not all existing b's necessarily converted from a's
            set_string_to_u(display_string_scratch, curr_display, 10);
            indices_scratch.clear();
            indices_scratch.extend(
                display_string_scratch.as_bytes()
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &b)| (b == *with_b).then_some(i)),
            );
            if !indices_scratch.is_empty() {
                // push all possibile combinations of these indices being either with_b or replace_a
                for mask in 1..(1usize << indices_scratch.len()) {  // exclude 0 because if nothing changes, this operation is not worth doing at all
                    for bit_index in 0..indices_scratch.len() {
                        unsafe {    // look how reckless we are!
                            if mask & (1usize << bit_index) != 0 {
                                // had been changed when button was pushed
                                display_string_scratch.as_bytes_mut()[indices_scratch[bit_index]] = *replace_a;
                            } else {
                                // had not been changed when button was pushed, because was already of value with_b
                                display_string_scratch.as_bytes_mut()[indices_scratch[bit_index]] = *with_b;
                            }
                        }
                    }
                    let new_num = display_string_scratch.parse().unwrap();
                    if new_num == 0 {
                        *any_went_to_zero = true;
                    } else {
                        possible_nums.push(new_num);
                    }
                }
            }
        },
        Button::Octal => {
            // is reversible if curr display is a valid octal number, and can be converted back to decimal, AND is changed from the original in the process
            set_string_to_u(display_string_scratch, curr_display, 10);
            match u32::from_str_radix(display_string_scratch, 8) {
                Ok(val) => {
                    if val as usize != curr_display {
                        if val == 0 {
                            *any_went_to_zero = true;
                        } else {
                            possible_nums.push(val as usize);
                        }
                    }
                },
                _ => {}
            }
        },
        Button::Backspace => {
            // is reversible by adding any digit 0-9 to the end, as long as that does not make the value overflow the limit
            let new_display_base = curr_display * 10;
            for digit in 0usize..=9usize {
                let new_display = new_display_base + digit;
                if new_display <= max_value {
                    possible_nums.push(new_display);
                } else {
                    break;
                }
            }
        },
    }
}

fn process(filename: &str, strategy: Strategy, verbose: bool) {
    let text = match read_to_string(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    println!("Processing contents of {}", filename);

    let mut button_list = Vec::<Button>::with_capacity(16);
    let button_text_list = text.split_whitespace().collect::<Vec<&str>>();
    for button_text in &button_text_list {
        let mut button_text_iter = button_text.chars().into_iter();

        assert_eq!(button_text_iter.next().unwrap(), '[');

        if *button_text == "[oct]" {
            button_list.push(Button::Octal);
        } else if *button_text == "[bksp]" {
            button_list.push(Button::Backspace);
        } else {
            let first = button_text_iter.next().unwrap();

            if first.is_numeric() {
                let second = button_text_iter.next().unwrap();
                if second == ']' {
                    button_list.push(Button::Number(first as u8 - '0' as u8));
                } else {
                    assert_eq!(second, '-');
                    assert_eq!(button_text_iter.next().unwrap(), '>');

                    let replace_with_digit = button_text_iter.next().unwrap();
                    assert!(replace_with_digit.is_numeric());

                    button_list.push(Button::ReplaceNumber(first as u8 - '0' as u8, replace_with_digit as u8 - '0' as u8));
                }
            } else if first == '*' {
                let second = button_text_iter.next().unwrap();
                assert!(second.is_numeric());

                button_list.push(Button::MulNumber(second as u8 - '0' as u8));
            } else {
                assert_eq!(first, '/');

                let second = button_text_iter.next().unwrap();
                assert!(second.is_numeric());

                button_list.push(Button::DivNumber(second as u8 - '0' as u8));
            }
        }
    }

    let mut total_numbers = 0usize;
    let mut display_string_scratch = String::with_capacity(32);

    if let Strategy::ButtonSequenceLimit(max) = strategy {
        let mut combo_iter = ComboIterator::with_capacity(button_list.len());

        let mut num_set = HashSet::<usize>::from([0]);

        if verbose {
            println!("  0: (no buttons pushed)");
        }

        for num_buttons in 1..=max {
            if verbose {
                println!("  {{testing {num_buttons} button sequences}}");
            }

            combo_iter.reset(button_list.len(), num_buttons);

            while let Some(curr_combo) = combo_iter.next() {
                /*if verbose {
                    print!("  {{testing combo:");
                    for num in curr_combo {
                        print!(" {num}");
                    }
                    println!("}}");
                }*/

                // execute the button list
                
                let mut curr_display = 0;
                for button_exec_index in curr_combo {
                    apply_button_to_curr_display(&mut curr_display, &button_list[*button_exec_index], &mut display_string_scratch);
                }

                if num_set.insert(curr_display) {
                    if verbose {
                        print!("  {curr_display}: ");
                        for button_index in curr_combo {
                            print!("{}", button_text_list[*button_index]);
                        }
                        println!(", total = {total_numbers} + {curr_display} = {}", total_numbers + curr_display);
                    }

                    total_numbers += curr_display;
                }
            }
        }
    } else if let Strategy::DigitLimit(digit_limit) = strategy {
        let max_curr_display = 10usize.pow(digit_limit) - 1;

        let mut can_go_to_zero_set = HashSet::<usize>::new();
        let mut visited_value_set = HashSet::<usize>::new();
        let mut indices_scratch = Vec::<usize>::with_capacity(4);

        fn can_go_to_zero_recursive(
            display: usize,
            max_value: usize,
            display_string_scratch: &mut String,
            indices_scratch: &mut Vec<usize>,
            can_go_to_zero_set: &mut HashSet<usize>,
            visited_value_set: &mut HashSet<usize>,
            button_list: &Vec<Button>,
            button_text_list: &Vec<&str>,
            verbose: bool,
            recursion_depth: usize,
        ) -> bool {
            if can_go_to_zero_set.contains(&display) {
                if verbose {
                    println!("  display {display} already flagged as can go to zero");
                }
                return true;
            }

            if visited_value_set.contains(&display) {
                if verbose {
                    println!("  display {display} already visited");
                }
                return false;
            }

            visited_value_set.insert(display);

            for (button_index, button) in button_list.iter().enumerate() {
                let mut any_went_to_zero = false;
                let mut possible_nums = PossibleNumsArray::new();
                reverse_apply_button_to_curr_display(display, max_value, button, display_string_scratch, indices_scratch, &mut possible_nums, &mut any_went_to_zero);
                if any_went_to_zero {
                    can_go_to_zero_set.insert(display);
                    if verbose {
                        println!("  went to zero after applying button {} in reverse to display value {} -- recursion depth {recursion_depth}", button_text_list[button_index], display);
                    }
                    return true;
                }

                for (pn_index, pn) in possible_nums.iter().enumerate() {
                    if verbose {
                        println!("  recursively calling with value {pn} ({}/{}) after applying button {} in reverse to display value {} -- recursion depth {recursion_depth}", pn_index + 1, possible_nums.len(), button_text_list[button_index], display);
                    }
                    if can_go_to_zero_recursive(*pn, max_value, display_string_scratch, indices_scratch, can_go_to_zero_set, visited_value_set, button_list, button_text_list, verbose, recursion_depth + 1) {
                        return true;
                    }
                }
            }

            false
        }

        for curr_display in 1..=max_curr_display {
            // see if we can get to 0 using any combination of reverse-buttoning

            if can_go_to_zero_recursive(curr_display, max_curr_display, &mut display_string_scratch, &mut indices_scratch, &mut can_go_to_zero_set, &mut visited_value_set, &button_list, &button_text_list, verbose, 0) {
                total_numbers += curr_display;
            }
        }

        /*
        let mut num_count_map = HashMap::<usize, usize>::new();

        let mut button_sequence = vec![0usize];
        let mut value_stack = vec![0usize];
        let mut curr_display = 0usize;
        apply_button_to_curr_display(&mut curr_display, &button_list[*button_sequence.last().unwrap()], &mut display_string_scratch);

        fn print_curr_state(context: &str, button_text_list: &Vec<&str>, button_sequence: &Vec<usize>, value_stack: &Vec<usize>, curr_display: usize) {
            print!("  buttons{context}: ");
            for button_index in button_sequence {
                print!("{}", button_text_list[*button_index]);
            }
            print!(", values in stack:");
            for value in value_stack {
                print!(" {}", value);
            }
            println!(", curr display = {curr_display}");

            println!("  counts of buttons in stack:  {} of {}, {} of {}, {} of {}",
                button_sequence.iter().filter(|&&x| x == 0).count(), button_text_list[0],
                button_sequence.iter().filter(|&&x| x == 1).count(), button_text_list[1],
                button_sequence.iter().filter(|&&x| x == 2).count(), button_text_list[2],
            );
        }

        if verbose {
            print_curr_state("", &button_text_list, &button_sequence, &value_stack, curr_display);
        }

        let mut count = 0usize;
        loop {
            //let prev_count = count;
            //let divisor = 10_000_000_usize;
            count += 1;
            //if prev_count/divisor != count/divisor {
            //    println!("count = {count}");
            //}
            if count > 1000 {
                println!("Breaking out at count = {count}");
                break;
            }

            if button_sequence.is_empty() {
                break;
            }
            assert_eq!(button_sequence.len(), value_stack.len());

            if curr_display > max_curr_display || (!value_stack.is_empty() && *value_stack.last().unwrap() == curr_display) {
                assert!(!value_stack.is_empty());
                
                loop {
                    let last_button_index = button_sequence.last_mut().unwrap();
                    *last_button_index += 1;
                    if *last_button_index < button_list.len() {
                        curr_display = *value_stack.last().unwrap();
                        apply_button_to_curr_display(&mut curr_display, &button_list[*last_button_index], &mut display_string_scratch);
                        if verbose {
                            print_curr_state(" after incrementing", &button_text_list, &button_sequence, &value_stack, curr_display);
                        }
                        break;
                    } else {
                        curr_display = value_stack.pop().unwrap();
                        button_sequence.pop();

                        if button_sequence.is_empty() {
                            break;
                        }

                        if verbose {
                            print_curr_state(" after popping", &button_text_list, &button_sequence, &value_stack, curr_display);
                        }
                    }
                }
            } else {
                let num_count = num_count_map.entry(curr_display).or_insert(0usize);
                *num_count += 1;
                if *num_count == 1 {
                    if curr_display == 573 {   //verbose {
                        println!("  ***** added {curr_display} to set!  total = {} + {} = {};  count = {count}", total_numbers, curr_display, total_numbers + curr_display);
                        print_curr_state(" after adding", &button_text_list, &button_sequence, &value_stack, curr_display);
                    }

                    total_numbers += curr_display;
                } else if curr_display == 573 {
                    println!("  ***** {curr_display} already in map, with count = {}!  total = {} + {} = {};  count = {count}", *num_count, total_numbers, curr_display, total_numbers + curr_display);
                    print_curr_state(" after finding", &button_text_list, &button_sequence, &value_stack, curr_display);

                    panic!("First to get a second one")
                }
                button_sequence.push(0);
                value_stack.push(curr_display);
                apply_button_to_curr_display(&mut curr_display, &button_list[0], &mut display_string_scratch);
                if verbose {
                    print_curr_state(" after pushing", &button_text_list, &button_sequence, &value_stack, curr_display);
                }
            }
        }
        */
    }

    println!("  Total = {total_numbers}");
}

fn main() {
    //process("Example.txt", Strategy::ButtonSequenceLimit(3), true);
    process("Input.txt", Strategy::ButtonSequenceLimit(3), false);
    process("Example.txt", Strategy::DigitLimit(4), true);
    //process("Input.txt", Strategy::DigitLimit(4), false);
}
