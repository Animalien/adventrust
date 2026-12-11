use std::collections::{HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};

use adventlib::*;

fn process(filename: &str, do_part_2: bool, verbose: bool) {
    let lines = match read_file_lines(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    println!("Processing contents of {}", filename);

    #[derive(Clone)]
    enum LocationHint {
        RelativeTo { ref_loc: u64, x_offset: isize, y_offset: isize },
        Between { ref_loc1: u64, ref_loc2: u64 },
    }

    #[derive(Clone, Default)]
    struct Location {
        name: String,
        found: Option<(isize, isize)>,
        location_hints: Vec<LocationHint>,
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
        let this_loc = map.get_mut(&name_hash).unwrap();
        
        if verbose {
            println!("  updating dependencies for {}", this_loc.name);
        }

        let dependencies = std::mem::take(&mut this_loc.locs_that_depend_on_this);
        for dep_name_hash in &dependencies {
            let dep_loc = map.get_mut(&dep_name_hash).unwrap();
            if dep_loc.found.is_some() {
                continue;
            }

            let hints = std::mem::take(&mut dep_loc.location_hints);
            for loc_hint in &hints {
                match loc_hint {
                    LocationHint::RelativeTo { ref_loc, x_offset, y_offset } => {
                        if let Some((x, y)) = map.get(&ref_loc).unwrap().found {
                            get_mut_location(map, *dep_name_hash).found = Some((x + x_offset, y + y_offset));
                            update_dependencies(map, *dep_name_hash, verbose);
                        }
                    },
                    LocationHint::Between { ref_loc1, ref_loc2 } => {
                        if let Some((x1, y1)) = &map.get(&ref_loc1).unwrap().found && let Some((x2, y2)) = &map.get(&ref_loc2).unwrap().found {
                            get_mut_location(map, *dep_name_hash).found = Some(((x1 + x2) / 2, (y1 + y2) / 2));
                            update_dependencies(map, *dep_name_hash, verbose);
                        }
                    },
                }
            }
            map.get_mut(&dep_name_hash).unwrap().location_hints = hints;
        }
        map.get_mut(&name_hash).unwrap().locs_that_depend_on_this = dependencies;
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

            location.found = Some((x, y));

            update_dependencies(&mut map, name_hash, verbose);
        } else if third == "between" {
            let ref_loc1_name = token_iter.next().unwrap();
            let ref_loc1 = hash_name(ref_loc1_name);

            let and = token_iter.next().unwrap();
            assert_eq!(and, "and");

            let ref_loc2_name = token_iter.next().unwrap();
            let ref_loc2 = hash_name(ref_loc2_name);

            location.location_hints.push(LocationHint::Between { ref_loc1, ref_loc2 });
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

            location.location_hints.push(LocationHint::RelativeTo { ref_loc, x_offset, y_offset });
            let rl = get_mut_location(&mut map, ref_loc);
            rl.name = ref_loc_name.to_string();
            rl.locs_that_depend_on_this.push(name_hash);

            update_dependencies(&mut map, ref_loc, verbose);
        }
    }

    if true {
        let mut location_list: Vec<_> = map.iter().map(|(nh, loc)| loc.clone()).collect();
        location_list.sort_by(|a, b| a.name.cmp(&b.name));
        println!("  Location map:");
        for location in location_list {
            if let Some((x, y)) = location.found {
                println!("    {} is at {x},{y}", location.name)
            } else {
                for hint in &location.location_hints {
                    match hint {
                        LocationHint::Between { ref_loc1, ref_loc2 } => {
                            println!("    {} is Between {} and {}", location.name, map.get(&ref_loc1).unwrap().name, map.get(&ref_loc2).unwrap().name);
                        },
                        LocationHint::RelativeTo { ref_loc, x_offset, y_offset } => {
                            println!("    {} is {x_offset},{y_offset} RelativeTo {}", location.name, map.get(&ref_loc).unwrap().name);
                        },
                    }
                }
            }
        }
    }

    let Some((x, y)) = map.get(&hash_name("SHOVEL")).unwrap().found else { panic!("SHOVEL is not Found!") };
    println!("  Location of SHOVEL is {x},{y}");

    /*
    if !do_part_2 {
        return;
    }
    */

}

fn main() {
    process("Example.txt", false, true);
    process("Input.txt", true, false);
}
