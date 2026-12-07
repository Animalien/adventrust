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
    let mut num_set = HashSet::<usize>::from([0]);

    let mut display_string_scratch = String::with_capacity(32);

    if let Strategy::ButtonSequenceLimit(max) = strategy {
        let mut combo_iter = ComboIterator::with_capacity(button_list.len());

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
        }

        if verbose {
            print_curr_state("", &button_text_list, &button_sequence, &value_stack, curr_display);
        }

        let mut count = 0usize;
        loop {
            let prev_count = count;
            let divisor = 10_000_000_usize;
            count += 1;
            if prev_count/divisor != count/divisor {
                println!("count = {count}");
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
                if num_set.insert(curr_display) {
                    if verbose {
                        println!("  added {curr_display} to set!  total = {} + {} = {}", total_numbers, curr_display, total_numbers + curr_display);
                    }

                    total_numbers += curr_display;
                }
                button_sequence.push(0);
                value_stack.push(curr_display);
                apply_button_to_curr_display(&mut curr_display, &button_list[0], &mut display_string_scratch);
                if verbose {
                    print_curr_state(" after pushing", &button_text_list, &button_sequence, &value_stack, curr_display);
                }
            }
        }
    }

    println!("  Total = {total_numbers}");
}

fn main() {
    //process("Example.txt", Strategy::ButtonSequenceLimit(3), true);
    process("Input.txt", Strategy::ButtonSequenceLimit(3), false);
    process("Example.txt", Strategy::DigitLimit(4), false); //true);
    //process("Input.txt", Strategy::DigitLimit(4), false);
}
