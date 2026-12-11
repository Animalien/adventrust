use std::collections::{VecDeque, HashMap, hash_map::Entry, HashSet};

use adventlib::*;

fn process(filename: &str, part_2_beacon_coords: &[(usize, isize, isize)], part_2_find_id: usize, verbose: bool) {
    let lines = match read_file_lines(filename) {
        Err(err) => {
            println!("process failed: {:?}", err);
            return;
        }
        Ok(val) => val
    };

    println!("Processing contents of {}", filename);

    let mut map = HashMap::<usize, Vec<usize>>::new();
    for line in &lines {
        let mut nums_iter = line.split(&['-', ',']).map(|tok| tok.parse::<usize>().unwrap());

        let first_num = nums_iter.next().unwrap();
        for other_num in nums_iter {
            map.entry(first_num).or_insert_with(Vec::new).push(other_num);
            map.entry(other_num).or_insert_with(Vec::new).push(first_num);
        }
    }

    ///////////////////////////////////////////////////////////////
    // part 1

    let num_nodes_on_side = (map.len() as f64).sqrt() as usize;
    let num_paths_on_side = num_nodes_on_side - 1;
    let distance_to_center = num_paths_on_side;

    println!("  num_nodes_on_side = {num_nodes_on_side}, num_paths_on_side = distance_to_center = {num_paths_on_side}");

    struct Corner {
        id: usize,
        nodes_deque: VecDeque<(usize, usize)>,
        visited: HashSet<usize>,
        at_proper_distance: HashSet<usize>,
        edge1: Vec<usize>,
        edge2: Vec<usize>,
    }

    // establish corners

    let mut corner_list = Vec::<Corner>::with_capacity(4);
    for (id, neighbors) in &map {
        if neighbors.len() == 2 {
            corner_list.push(
                Corner {
                    id: *id,
                    nodes_deque: VecDeque::<(usize, usize)>::new(),
                    visited: HashSet::<usize>::from([*id]),
                    at_proper_distance: HashSet::<usize>::new(),
                    edge1: vec![*id],
                    edge2: vec![*id],
                }
            );
            corner_list.last_mut().unwrap().nodes_deque.push_back((*id, 0));

            if verbose {
                println!("  found a corner at id {id}");
            }
        }
    }
    
    // sort by id simply to have the same corner order each run
    corner_list.sort_by_key(|corner| corner.id);

    // loop through corners to find set of nodes at proper distance

    for corner in &mut corner_list {
        if verbose {
            println!("  looking at corner id {}", corner.id);
        }
        while let Some((id, dist)) = corner.nodes_deque.pop_front() {
            let neighbors = map.get(&id).unwrap();
            let neighbor_dist = dist + 1;
            if neighbor_dist <= distance_to_center {
                for neighbor_id in neighbors {
                    if corner.visited.contains(neighbor_id) {
                        continue;
                    }

                    if map[neighbor_id].len() <= 3 {
                        if *corner.edge1.last().unwrap() == id {
                            corner.edge1.push(*neighbor_id);

                            if neighbor_dist == distance_to_center {
                                assert_eq!(corner.edge1.len(), num_nodes_on_side);
                            }
                        } else if *corner.edge2.last().unwrap() == id {
                            corner.edge2.push(*neighbor_id);

                            if neighbor_dist == distance_to_center {
                                assert_eq!(corner.edge2.len(), num_nodes_on_side);
                            }
                        }
                    }

                    corner.visited.insert(*neighbor_id);
                    if neighbor_dist < distance_to_center {
                        corner.nodes_deque.push_back((*neighbor_id, neighbor_dist));

                        if verbose {
                            println!("    found a neighbor at distance {neighbor_dist}, id = {neighbor_id}");
                        }
                    } else {
                        corner.at_proper_distance.insert(*neighbor_id);

                        if verbose {
                            println!("    found a neighbor at distance_to_center, id = {neighbor_id}");

                            if map[neighbor_id].len() <= 3 {
                                print!("    edge1:");
                                for edge_id in &corner.edge1 {
                                    print!(" {edge_id}");
                                }
                                println!("");

                                print!("    edge2:");
                                for edge_id in &corner.edge2 {
                                    print!(" {edge_id}");
                                }
                                println!("");
                            }
                        }
                    }
                }
            }
        }
    }

    let mut at_proper_distance = corner_list[0].at_proper_distance.clone();
    for corner_index in 1..corner_list.len() {
        at_proper_distance.retain(|item| corner_list[corner_index].at_proper_distance.contains(item));
    }

    if at_proper_distance.len() == 1 {
        let center_id = at_proper_distance.iter().next().unwrap();
        println!("  part 1: id of center node = {center_id}");
    } else {
        panic!("Aw crap, we fudged");
    }

    ///////////////////////////////////////////////////////////////
    // part 2

    // put the corners into actual adjacency order

    let mut new_corner_list = Vec::<Corner>::with_capacity(4);
    new_corner_list.push(corner_list.pop().unwrap());

    while !corner_list.is_empty() {
        let next_new_corner_index = corner_list.iter().position(|c| c.at_proper_distance.contains(&new_corner_list.last().unwrap().id)).unwrap();
        new_corner_list.push(corner_list.swap_remove(next_new_corner_index));
    }

    if verbose {
        println!("  Corners:");
    }
    assert_eq!(new_corner_list.len(), 4);
    for corner_index in 0..new_corner_list.len() {
        let neighbor_index_prev = (corner_index + new_corner_list.len() - 1) % new_corner_list.len();
        let neighbor_index_next = (corner_index + 1) % new_corner_list.len();

        if new_corner_list[neighbor_index_prev].id == *new_corner_list[corner_index].edge1.last().unwrap() {
            assert_eq!(new_corner_list[neighbor_index_next].id, *new_corner_list[corner_index].edge2.last().unwrap());
        } else {
            assert_eq!(new_corner_list[neighbor_index_prev].id, *new_corner_list[corner_index].edge2.last().unwrap());

            // swap edge lists so edge1 always goes previous
            let edge1_list = std::mem::replace(&mut new_corner_list[corner_index].edge1, Vec::<usize>::new());
            let edge2_list = std::mem::replace(&mut new_corner_list[corner_index].edge2, Vec::<usize>::new());
            new_corner_list[corner_index].edge1 = edge2_list;
            new_corner_list[corner_index].edge2 = edge1_list;

            assert_eq!(new_corner_list[neighbor_index_prev].id, *new_corner_list[corner_index].edge1.last().unwrap());
            assert_eq!(new_corner_list[neighbor_index_next].id, *new_corner_list[corner_index].edge2.last().unwrap());
        }

        assert!(new_corner_list[corner_index].at_proper_distance.contains(&new_corner_list[neighbor_index_prev].id));
        assert!(new_corner_list[corner_index].at_proper_distance.contains(&new_corner_list[neighbor_index_next].id));

        if verbose {
            println!("    corner at index {corner_index}:");
            print!("      edge1:");
            for edge_id in &new_corner_list[corner_index].edge1 {
                print!(" {edge_id}");
            }
            print!("\n      edge2:");
            for edge_id in &new_corner_list[corner_index].edge2 {
                print!(" {edge_id}");
            }
            println!("");
        }
    }

    // start assigning "pre-coords" to id's in grid, considering new_corner_list[0] to be lower-left, and "next corner" goes in the +X direction
    // note "pre-coords" means we will have to then transform them to the new coord system
    // also note we can stop after we have given coords to the three beacons and to the id we're trying to find

    let mut pre_coords_map = HashMap::<usize, (isize, isize)>::new();
    let mut beacon_pre_coords_count = 0usize;
    let mut pre_coords_for_finder = false;

    // assign pre-coords to all the edges

    fn set_pre_coords(
        pre_coords_map: &mut HashMap<usize, (isize, isize)>,
        part_2_beacon_coords: &[(usize, isize, isize)],
        part_2_find_id: usize,
        beacon_pre_coords_count: &mut usize,
        pre_coords_for_finder: &mut bool,
        id: usize, x: isize, y: isize,
        verbose: bool,
    ) -> bool {
        match pre_coords_map.entry(id) {
            Entry::Vacant(entry) => {
                entry.insert((x,y));

                if verbose {
                    println!("  id {id} is getting {x},{y}");
                }

                for (beacon_id, _, _) in part_2_beacon_coords {
                    if id == *beacon_id {
                        *beacon_pre_coords_count += 1;
                    }
                }
                if id == part_2_find_id {
                    *pre_coords_for_finder = true;
                }
            },
            _ => {},
        }

        *beacon_pre_coords_count == part_2_beacon_coords.len() && *pre_coords_for_finder
    }

    // lower-left, extends to +X
    let mut x = 0isize;
    let y = 0isize;
    for edge_id in &new_corner_list[0].edge2 {
        set_pre_coords(&mut pre_coords_map, part_2_beacon_coords, part_2_find_id, &mut beacon_pre_coords_count, &mut pre_coords_for_finder, *edge_id, x, y, verbose);
        x += 1;
    }

    // lower-right, extends to +Y
    let x = num_paths_on_side as isize;
    let mut y = 0isize;
    for edge_id in &new_corner_list[1].edge2 {
        set_pre_coords(&mut pre_coords_map, part_2_beacon_coords, part_2_find_id, &mut beacon_pre_coords_count, &mut pre_coords_for_finder, *edge_id, x, y, verbose);
        y += 1;
    }

    // upper-right, extends to -X
    let mut x = num_paths_on_side as isize;
    let y = num_paths_on_side as isize;
    for edge_id in &new_corner_list[2].edge2 {
        set_pre_coords(&mut pre_coords_map, part_2_beacon_coords, part_2_find_id, &mut beacon_pre_coords_count, &mut pre_coords_for_finder, *edge_id, x, y, verbose);
        x -= 1;
    }

    // upper-left, extends to -Y
    let x = 0isize;
    let mut y = num_paths_on_side as isize;
    for edge_id in &new_corner_list[3].edge2 {
        set_pre_coords(&mut pre_coords_map, part_2_beacon_coords, part_2_find_id, &mut beacon_pre_coords_count, &mut pre_coords_for_finder, *edge_id, x, y, verbose);
        y -= 1;
    }

    let start_edge = new_corner_list[0].edge2.clone();
    let mut sweep_edge = new_corner_list[0].edge1.clone();
    let mut next_sweep_edge = Vec::<usize>::with_capacity(sweep_edge.capacity());

    // now fill in coordinates using previously-assigned id's as anchors
    'outer_loop:
    for start_edge_index in 1..num_paths_on_side {
        let y = start_edge_index as isize;
        next_sweep_edge.clear();
        next_sweep_edge.push(start_edge[start_edge_index]);
        for sweep_edge_index in 1..num_paths_on_side {
            let x = sweep_edge_index as isize;

            let check_id = sweep_edge[sweep_edge_index];
            let check_neighbors = &map[&check_id];
            let next_sweep_id = *check_neighbors.iter().find(|&neighbor_id| !pre_coords_map.contains_key(neighbor_id)).unwrap();

            next_sweep_edge.push(next_sweep_id);
            if set_pre_coords(&mut pre_coords_map, part_2_beacon_coords, part_2_find_id, &mut beacon_pre_coords_count, &mut pre_coords_for_finder, next_sweep_id, x, y, verbose) {
                break 'outer_loop;
            }
        }

        std::mem::swap(&mut sweep_edge, &mut next_sweep_edge);
    }

    if verbose {
        println!("  pre_coords_map:");
        let mut pre_coords_list: Vec<_> = pre_coords_map.iter().collect();
        pre_coords_list.sort_by_key(|kv| kv.0);
        for (id, (x, y)) in &pre_coords_list {
            println!("    id {id} is at {x},{y}");
        }
    }

    assert_eq!(beacon_pre_coords_count, part_2_beacon_coords.len());
    assert!(pre_coords_for_finder);

    // now we have to figure out the transform between "pre-coordinates" and actual coordinates

    let beacon_0_pre_coords = pre_coords_map[&part_2_beacon_coords[0].0];
    let beacon_1_pre_coords = pre_coords_map[&part_2_beacon_coords[1].0];
    let beacon_2_pre_coords = pre_coords_map[&part_2_beacon_coords[2].0];

    let grid_transform = GridTransform::from_3_points(
        [beacon_0_pre_coords, beacon_1_pre_coords, beacon_2_pre_coords],
        [(part_2_beacon_coords[0].1, part_2_beacon_coords[0].2), (part_2_beacon_coords[1].1, part_2_beacon_coords[1].2), (part_2_beacon_coords[2].1, part_2_beacon_coords[2].2)],
    ).unwrap();

    let found_pre_coords = pre_coords_map[&part_2_find_id];
    let found_coords = grid_transform.transform(found_pre_coords);

    println!("  coordinates of node at id {part_2_find_id} = {},{}", found_coords.0, found_coords.1);
}

fn main() {
    process("Example.txt", &[(1, 11, 20), (2, 10, 22), (3, 12, 20)], 7, true);
    process("Input.txt", &[(1, 47, 30), (2, 29, 59), (3, 56, 35)], 2026, false);
}
