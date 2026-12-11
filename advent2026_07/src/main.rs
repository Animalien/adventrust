use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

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

    #[derive(Default)]
    enum LocationState {
        #[default]
        Lost,
        RelativeTo { ref_loc: u64, x_offset: isize, y_offset: isize },
        Between { ref_loc1: u64, ref_loc2: u64 },
        Found { x: isize, y: isize },
    }

    #[derive(Default)]
    struct Location {
        name: String,
        state: LocationState,
        locs_that_depend_on_this: Vec<u64>,
    }

    let mut map = HashMap::<u64, Location>::new();

    fn hash_name(name: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        name.hash(&mut hasher);
        hasher.finish()
    }

    fn get_mut_location<'a>(map: &'a mut HashMap<u64, Location>, name_hash: u64) -> &'a mut Location {
        map.entry(name_hash).or_insert(Location::default())
    }

    fn update_dependencies(map: &mut HashMap<u64, Location>, name_hash: u64, verbose: bool) {
        let this_loc = map.get(&name_hash).unwrap();
        
        if verbose {
            println!("  updating dependencies for {}", this_loc.name);
        }

        let dependencies = this_loc.locs_that_depend_on_this.clone();
        for dep_name_hash in &dependencies {
            let dep_loc = map.get(&dep_name_hash).unwrap();
            match dep_loc.state {
                LocationState::Between { ref_loc1, ref_loc2 } => {
                    if let LocationState::Found { x: x1, y: y1 } = &map.get(&ref_loc1).unwrap().state && let LocationState::Found { x: x2, y: y2 } = &map.get(&ref_loc2).unwrap().state {
                        get_mut_location(map, *dep_name_hash).state = LocationState::Found { x: (x1 + x2) / 2, y: (y1 + y2) / 2 };
                        update_dependencies(map, *dep_name_hash, verbose);
                    }
                },
                LocationState::RelativeTo { ref_loc, x_offset, y_offset } => {
                    if let LocationState::Found { x, y } = &map.get(&ref_loc).unwrap().state {
                        get_mut_location(map, *dep_name_hash).state = LocationState::Found { x: *x + x_offset, y: *y + y_offset };
                        update_dependencies(map, *dep_name_hash, verbose);
                    }
                },
                _ => {},
            }
        }
    }

    for line in &lines {
        let mut token_iter = line.split(' ');

        let name = token_iter.next().unwrap();
        let name_hash = hash_name(name);

        let location = get_mut_location(&mut map, name_hash);
        location.name = name.to_string();

        let is = token_iter.next().unwrap();
        assert_eq!(is, "is");

        let third = token_iter.next().unwrap();
        if third == "at" {
            let fourth = token_iter.next().unwrap();
            let mut coord_iter = fourth.split(',');
            let x = coord_iter.next().unwrap().parse::<isize>().unwrap();
            let y = coord_iter.next().unwrap().parse::<isize>().unwrap();

            location.state = LocationState::Found { x, y };

            update_dependencies(&mut map, name_hash, verbose);
        } else if third == "between" {
            let ref_loc1_name = token_iter.next().unwrap();
            let ref_loc1 = hash_name(ref_loc1_name);

            let and = token_iter.next().unwrap();
            assert_eq!(and, "and");

            let ref_loc2_name = token_iter.next().unwrap();
            let ref_loc2 = hash_name(ref_loc2_name);

            location.state = LocationState::Between { ref_loc1, ref_loc2 };
            let rl1 = get_mut_location(&mut map, ref_loc1);
            rl1.name = ref_loc1_name.to_string();
            rl1.locs_that_depend_on_this.push(name_hash);
            let rl2 = get_mut_location(&mut map, ref_loc2);
            rl2.name = ref_loc2_name.to_string();
            rl2.locs_that_depend_on_this.push(name_hash);

            update_dependencies(&mut map, ref_loc1, verbose);
            update_dependencies(&mut map, ref_loc2, verbose);
        } else {
            // must be the RelativeTo case

            let mut coord_iter = third.split(',');

            let x_offset = coord_iter.next().unwrap().parse::<isize>().unwrap();
            let y_offset = coord_iter.next().unwrap().parse::<isize>().unwrap();

            let from = token_iter.next().unwrap();
            assert_eq!(from, "from");

            let ref_loc_name = token_iter.next().unwrap();
            let ref_loc = hash_name(ref_loc_name);

            location.state = LocationState::RelativeTo { ref_loc, x_offset, y_offset };
            let rl = get_mut_location(&mut map, ref_loc);
            rl.name = ref_loc_name.to_string();
            rl.locs_that_depend_on_this.push(name_hash);

            update_dependencies(&mut map, ref_loc, verbose);
        }
    }

    if verbose {
        println!("  Location map:");
        for (_, location) in &map {
            match location.state {
                LocationState::Lost => {
                    println!("    {} is Lost", location.name);
                },
                LocationState::Found { x, y } => {
                    println!("    {} is Found at {x},{y}", location.name);
                },
                LocationState::Between { ref_loc1, ref_loc2 } => {
                    println!("    {} is Between {} and {}", location.name, map.get(&ref_loc1).unwrap().name, map.get(&ref_loc2).unwrap().name);
                },
                LocationState::RelativeTo { ref_loc, x_offset, y_offset } => {
                    println!("    {} is {x_offset},{y_offset} RelativeTo {}", location.name, map.get(&ref_loc).unwrap().name);
                },
            }
        }
    }

    let LocationState::Found { x, y } = map.get(&hash_name("SHOVEL")).unwrap().state else { panic!("SHOVEL is not Found!") };
    println!("  Location of SHOVEL is {x},{y}");
}

fn main() {
    process("Example.txt", true);
    process("Input.txt", false);
}
