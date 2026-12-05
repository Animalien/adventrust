use std::collections::HashSet;
use std::fs::read_to_string;

use adventlib::*;


fn process(filename: &str, verbose: bool) {
    let text = match read_to_string(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    println!("Processing contents of {}", filename);

    enum Button {
        Number(u8),
        MulNumber(u8),
        DivNumber(u8),
        ReplaceNumber(u8, u8),
        Octal,
        Backspace,
    }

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
    let mut combo_iter = ComboIterator::with_capacity(button_list.len());
    let mut display_string = String::with_capacity(32);

    if verbose {
        println!("  0: (no buttons pushed)");
    }

    for num_buttons in 1..=3 {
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
                let button_exec = &button_list[*button_exec_index];
                match button_exec {
                    Button::Number(num) => {
                        if curr_display == 0 {
                            curr_display = *num as usize;
                        } else {
                            curr_display *= 10;
                            curr_display += *num as usize;
                        };
                    }
                    Button::MulNumber(num) => {
                        curr_display *= *num as usize;
                    },
                    Button::DivNumber(num) => {
                        curr_display /= *num as usize;
                    },
                    Button::ReplaceNumber(replace_a, with_b) => {
                        set_string_to_u(&mut display_string, curr_display, 10);
                        replace_ascii_chars(&mut display_string, (replace_a + '0' as u8) as char, (with_b + '0' as u8) as char);
                        curr_display = display_string.parse().unwrap();
                    },
                    Button::Octal => {
                        set_string_to_u(&mut display_string, curr_display, 8);
                        curr_display = display_string.parse().unwrap();
                    },
                    Button::Backspace => {
                        curr_display /= 10;
                    },
                }
            }

            if num_set.insert(curr_display) {
                if verbose {
                    print!("  {curr_display}:");
                    for button_index in curr_combo {
                        print!(" {}", button_text_list[*button_index]);
                    }
                    println!(", total = {total_numbers} + {curr_display} = {}", total_numbers + curr_display);
                }

                total_numbers += curr_display;
            }
        }
    }

    println!("  Total = {total_numbers}");
}

fn main() {
    process("Example.txt", true);
    process("Input.txt", false);
}
