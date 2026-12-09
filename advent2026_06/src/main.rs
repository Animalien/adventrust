use std::collections::{VecDeque, HashMap, HashSet};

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
    }

    // establish corners

    let mut corner_list = Vec::<Corner>::with_capacity(4);
    for (id, neighbors) in &map {
        if neighbors.len() == 2 {
            corner_list.push(Corner { id: *id, nodes_deque: VecDeque::<(usize, usize)>::new(), visited: HashSet::<usize>::new(), at_proper_distance: HashSet::<usize>::new() });
            corner_list.last_mut().unwrap().nodes_deque.push_back((*id, 0));

            if verbose {
                println!("  found a corner at id {id}");
            }
        }
    }

    // loop through corners to find set of nodes at proper distance

    for corner in &mut corner_list {
        if verbose {
            println!("  looking at corner id {}", corner.id);
        }
        while let Some((id, dist)) = corner.nodes_deque.pop_front() {
            let neighbors = map.get(&id).unwrap();
            let neighbor_dist = dist + 1;
            if neighbor_dist < distance_to_center {
                for neighbor_id in neighbors {
                    if corner.visited.contains(neighbor_id) {
                        continue;
                    }

                    corner.visited.insert(*neighbor_id);
                    corner.nodes_deque.push_back((*neighbor_id, neighbor_dist));

                    if verbose {
                        println!("    found a neighbor at distance {neighbor_dist}, id = {neighbor_id}");
                    }
                }
            } else if neighbor_dist == distance_to_center {
                for neighbor_id in neighbors {
                    if corner.visited.contains(neighbor_id) {
                        continue;
                    }

                    corner.visited.insert(*neighbor_id);
                    corner.at_proper_distance.insert(*neighbor_id);

                    if verbose {
                        println!("    found a neighbor at distance_to_center, id = {neighbor_id}");
                    }
                }
            }
        }
    }

    let mut acc_corner = corner_list.pop().unwrap();
    for other in &corner_list {
        acc_corner.at_proper_distance.retain(|item| other.at_proper_distance.contains(item));
    }

    if acc_corner.at_proper_distance.len() == 1 {
        let center_id = acc_corner.at_proper_distance.iter().next().unwrap();
        println!("  part 1: id of center node = {center_id}");
    } else {
        panic!("Aw crap, we fudged");
    }

    ///////////////////////////////////////////////////////////////
    // part 2

    struct Beacon {
        x: isize,
        y: isize,
        dist: Option<isize>,
    }

    let mut beacon_map = HashMap::<usize, Beacon>::new();
    for (id, x, y) in part_2_beacon_coords {
        beacon_map.insert(*id, Beacon { x: *x, y: *y, dist: None });
    }

    let mut visited_set = HashSet::<usize>::new();
    let mut id_dist_deque = VecDeque::<(usize, isize)>::with_capacity(map.len());
    id_dist_deque.push_back((part_2_find_id, 0));
    while beacon_map.iter().any(|(_id, b)| b.dist.is_none()) && let Some((id, dist)) = id_dist_deque.pop_front() {
        let neighbors = map.get(&id).unwrap();
        let neighbor_dist = dist + 1;

        for neighbor_id in neighbors {
            if visited_set.contains(neighbor_id) {
                continue;
            }
            visited_set.insert(*neighbor_id);

            if let Some(beacon) = beacon_map.get_mut(neighbor_id) {
                beacon.dist = Some(neighbor_dist);

                println!("  beacon at id {neighbor_id} found at distance {neighbor_dist}");
            }

            id_dist_deque.push_back((*neighbor_id, neighbor_dist));
        }
    }

    let mut beacon_overlap_coords_map = HashMap::<(isize, isize), HashSet<usize>>::new();
    let mut x_min = Option::<isize>::None;
    let mut x_max = Option::<isize>::None;
    let mut y_min = Option::<isize>::None;
    let mut y_max = Option::<isize>::None;
    for (beacon_id, beacon) in &beacon_map {
        let beacon_dist = beacon.dist.unwrap();

        x_min = x_min.map(|x| x.min(beacon.x - beacon_dist)).or(Some(beacon.x - beacon_dist));
        y_min = y_min.map(|y| y.min(beacon.y - beacon_dist)).or(Some(beacon.y - beacon_dist));
        x_max = x_max.map(|x| x.max(beacon.x + beacon_dist)).or(Some(beacon.x + beacon_dist));
        y_max = y_max.map(|y| y.max(beacon.y + beacon_dist)).or(Some(beacon.y + beacon_dist));

        for d in 0..=beacon_dist {
            beacon_overlap_coords_map.entry((beacon.x - (beacon_dist - d), beacon.y + d)).or_insert_with(HashSet::new).insert(*beacon_id);
            if d > 0 {
                beacon_overlap_coords_map.entry((beacon.x - (beacon_dist - d), beacon.y - d)).or_insert_with(HashSet::new).insert(*beacon_id);
            }

            if d < beacon_dist {
                beacon_overlap_coords_map.entry((beacon.x + (beacon_dist - d), beacon.y + d)).or_insert_with(HashSet::new).insert(*beacon_id);
                if d > 0 {
                    beacon_overlap_coords_map.entry((beacon.x + (beacon_dist - d), beacon.y - d)).or_insert_with(HashSet::new).insert(*beacon_id);
                }
            }
        }
    }

    println!("  Visual ({},{} to {},{}):", x_min.unwrap(), y_min.unwrap(), x_max.unwrap(), y_max.unwrap());
    for y in y_min.unwrap()..=y_max.unwrap() {
        print!("    ");
        for x in x_min.unwrap()..=x_max.unwrap() {
            if let Some(set) = beacon_overlap_coords_map.get(&(x, y)) {
                let mut value = 0u8;
                for beacon_index in 0..part_2_beacon_coords.len() {
                    if set.contains(&part_2_beacon_coords[beacon_index].0) {
                        value |= 1u8 << beacon_index;
                    }
                }
                print!("{}", ('0' as u8 + value) as char);
            } else {
                print!(".");
            }
        }
        println!("");
    }

    for ((x, y), overlap_set) in &beacon_overlap_coords_map {
        if overlap_set.len() == part_2_beacon_coords.len() {
            println!("  part 2: id {part_2_find_id} found at location {x},{y}!");
        }
    }
}

fn main() {
    process("Example.txt", &[(1, 11, 20), (2, 10, 22), (3, 12, 20)], 7, true);
    process("Input.txt", &[(1, 47, 30), (2, 29, 59), (3, 56, 35)], 2026, false);
}
