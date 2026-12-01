use adventlib::*;

use std::collections::HashMap;

fn process(filename: &str, top_3_least: bool, verbose: bool) {
    let lines = match read_file_lines(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    println!("Processing contents of {}", filename);

    let mut id_map = HashMap::<i32, usize>::new();
    for line in lines {
        let id = line.parse::<i32>().unwrap();
        let num = id_map.entry(id).or_insert(0);
        *num += 1;
    }

    let mut kv_list = id_map.into_iter().collect::<Vec<(i32, usize)>>();
    if top_3_least {
        kv_list.sort_by_key(|kv| kv.1);
    } else {
        kv_list.sort_by_key(|kv| std::cmp::Reverse(kv.1));
    }

    if verbose {
        println!("  Elements in map:");
        for (id, num) in &kv_list {
            println!("    map[{id}] = {num}");
        }
    }

    let product = kv_list[0].0 * kv_list[1].0 * kv_list[2].0;

    println!("  Product of {} frequent IDs ({}, {}, {}) = {product}", if top_3_least { "least" } else { "most" }, kv_list[0].0, kv_list[1].0, kv_list[2].0);
}

fn main() {
    process("Example.txt", false, true);
    process("Input.txt", false, false);
    process("Example.txt", true, true);
    process("Input.txt", true, false);
}
