use std::collections::{VecDeque, HashMap, HashSet};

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

    let mut map = HashMap::<usize, Vec<usize>>::new();
    for line in &lines {
        let mut nums_iter = line.split(&['-', ',']).map(|tok| tok.parse::<usize>().unwrap());

        let first_num = nums_iter.next().unwrap();
        for other_num in nums_iter {
            map.entry(first_num).or_insert_with(Vec::new).push(other_num);
            map.entry(other_num).or_insert_with(Vec::new).push(first_num);
        }
    }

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
        println!("  id of center node = {center_id}");
    } else {
        panic!("Aw crap, we fudged");
    }
}

fn main() {
    process("Example.txt", true);
    process("Input.txt", false);
}
