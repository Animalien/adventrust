use std::collections::HashSet;

use hashbrown::hash_map::EntryRef;
use hashbrown::HashMap;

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
        RelativeTo { ref_loc: String, x_offset: isize, y_offset: isize },
        Between { ref_loc1: String, ref_loc2: String },
    }

    #[derive(Clone, Default)]
    struct Location {
        found: Option<(isize, isize)>,
        location_hints: Vec<LocationHint>,
        locs_that_depend_on_this: HashSet<String>,
    }

    type LocationMap = HashMap<Box<str>, Location>;
    let mut map = LocationMap::new();

    fn get_mut_location<'a>(map: &'a mut LocationMap, name: &str) -> &'a mut Location {
        match map.entry_ref(name) {
            EntryRef::Occupied(entry) => {
                entry.into_mut()
            },
            EntryRef::Vacant(entry) => {
                entry.insert_with_key(name.into(), Location::default())
            },
        }
    }

    fn update_dependencies(map: &mut LocationMap, name: &str, verbose: bool) {
        let this_loc = map.get_mut(name).unwrap();
        
        if verbose {
            println!("  updating dependencies for {}", name);
        }

        let dependencies = std::mem::take(&mut this_loc.locs_that_depend_on_this);
        for dep_name in &dependencies {
            let dep_loc = get_mut_location(map, dep_name);
            if dep_loc.found.is_some() {
                continue;
            }

            let hints = std::mem::take(&mut dep_loc.location_hints);
            for loc_hint in &hints {
                match loc_hint {
                    LocationHint::RelativeTo { ref_loc, x_offset, y_offset } => {
                        if let Some((x, y)) = map.get(ref_loc.as_str()).unwrap().found {
                            get_mut_location(map, dep_name).found = Some((x + x_offset, y + y_offset));
                            update_dependencies(map, &dep_name, verbose);
                        }
                    },
                    LocationHint::Between { ref_loc1, ref_loc2 } => {
                        if let Some((x1, y1)) = &map.get(ref_loc1.as_str()).unwrap().found && let Some((x2, y2)) = &map.get(ref_loc2.as_str()).unwrap().found {
                            get_mut_location(map, dep_name).found = Some(((x1 + x2) / 2, (y1 + y2) / 2));
                            update_dependencies(map, &dep_name, verbose);
                        }
                    },
                }
            }
            map.get_mut(dep_name.as_str()).unwrap().location_hints = hints;
        }
        map.get_mut(name).unwrap().locs_that_depend_on_this = dependencies;
    }

    for line in &lines {
        let mut token_iter = line.split(' ');

        let name = token_iter.next().unwrap();
        let location = get_mut_location(&mut map, &name);

        let is = token_iter.next().unwrap();
        assert_eq!(is, "is");

        let third = token_iter.next().unwrap();
        if third == "at" {
            let fourth = token_iter.next().unwrap();
            let mut coord_iter = fourth.split(',');
            let x = coord_iter.next().unwrap().parse::<isize>().unwrap();
            let y = coord_iter.next().unwrap().parse::<isize>().unwrap();

            location.found = Some((x, y));

            update_dependencies(&mut map, &name, verbose);
        } else if third == "between" {
            let mut ref_loc1_name = token_iter.next().unwrap();

            let and = token_iter.next().unwrap();
            assert_eq!(and, "and");

            let mut ref_loc2_name = token_iter.next().unwrap();

            if ref_loc1_name > ref_loc2_name {
                std::mem::swap(&mut ref_loc1_name, &mut ref_loc2_name);
            }

            location.location_hints.push(LocationHint::Between { ref_loc1: ref_loc1_name.to_string(), ref_loc2: ref_loc2_name.to_string() });
            let rl1 = get_mut_location(&mut map, ref_loc1_name);
            rl1.locs_that_depend_on_this.insert(name.to_string());
            let rl2 = get_mut_location(&mut map, ref_loc2_name);
            rl2.locs_that_depend_on_this.insert(name.to_string());

            update_dependencies(&mut map, ref_loc1_name, verbose);
            update_dependencies(&mut map, ref_loc2_name, verbose);
        } else {
            // must be the RelativeTo case

            let mut coord_iter = third.split(',');

            let x_offset = coord_iter.next().unwrap().parse::<isize>().unwrap();
            let y_offset = coord_iter.next().unwrap().parse::<isize>().unwrap();

            let from = token_iter.next().unwrap();
            assert_eq!(from, "from");

            let ref_loc_name = token_iter.next().unwrap();

            location.location_hints.push(LocationHint::RelativeTo { ref_loc: ref_loc_name.to_string(), x_offset, y_offset });
            let rl = get_mut_location(&mut map, ref_loc_name);
            rl.locs_that_depend_on_this.insert(name.to_string());

            update_dependencies(&mut map, ref_loc_name, verbose);
        }
    }

    if true {
        let mut location_list: Vec<_> = map.iter().collect();
        location_list.sort_by(|(name1, _), (name2, _)| name1.cmp(name2));
        println!("  Location map:");
        for (name, location) in location_list {
            println!("    {name}:");
            if let Some((x, y)) = location.found {
                println!("      is at {x},{y}");
            } else {
                println!("      is lost");
                for hint in &location.location_hints {
                    match hint {
                        LocationHint::Between { ref_loc1, ref_loc2 } => {
                            println!("      is Between {ref_loc1} and {ref_loc2}");
                        },
                        LocationHint::RelativeTo { ref_loc, x_offset, y_offset } => {
                            println!("      is {x_offset},{y_offset} Relative To {ref_loc}");
                        },
                    }
                }
            }
            if !location.locs_that_depend_on_this.is_empty() {
                print!("      these locations depend on me:");
                let mut deps: Vec<_> = location.locs_that_depend_on_this.iter().collect();
                deps.sort();
                for dep in deps {
                    print!(" {dep}");
                }
                println!("");
            } else {
                println!("      no locations depend on me");
            }
        }
    }

    let Some((x, y)) = map.get("SHOVEL").unwrap().found else { panic!("SHOVEL is not Found!") };
    println!("  Location of SHOVEL is {x},{y}");

    if !do_part_2 {
        return;
    }

    let Some((x, y)) = map.get("X").unwrap().found else { panic!("X is not Found!") };
    println!("  Location of X is {x},{y}");
}

fn main() {
    process("Example.txt", false, true);
    process("Input.txt", true, false);
}
