use crate::io::read_file_lines;
use crate::problem::Problem;
use std::collections::{HashMap, HashSet};
use std::io::BufRead;

pub struct DaySix {}

fn remove_edge(mut nodes: HashMap<i32, Vec<i32>>) -> HashMap<i32, Vec<i32>> {

    let mut nodes_to_remove = HashSet::new();
    for node in nodes.iter() {
        if node.1.len() < 4 {
            nodes_to_remove.insert(*node.0);
        }
    }

    for node in nodes.iter_mut() {
        for node_to_remove in nodes_to_remove.iter() {
            if let Some(index) = node.1.iter().position(|&r| r == *node_to_remove) {
                node.1.remove(index);
            }
        }
    }

    for node_to_remove in nodes_to_remove.iter() {
        nodes.remove(node_to_remove);
    }

    nodes
}

impl Problem for DaySix {
    fn part_one(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let mut nodes: HashMap<i32, Vec<i32>> = HashMap::new();
        for line in content {
            let a = line.split("-").collect::<Vec<&str>>();
            let node = a.first().unwrap().parse::<i32>().unwrap();
            let neighbours_str = a.last().unwrap();
            let neighbours = if neighbours_str.contains(",") {
                neighbours_str
                    .split(",")
                    .map(|s| s.parse::<i32>().unwrap())
                    .collect::<Vec<i32>>()
            } else {
                vec![neighbours_str.parse::<i32>().unwrap()]
            };

            for neighbour in neighbours.iter() {
                if let Some(a) = nodes.get_mut(&neighbour) {
                    a.push(node);
                } else {
                    nodes.insert(*neighbour, vec![node]);
                };
            }

            if let Some(a) = nodes.get_mut(&node) {
                a.extend(&neighbours);
            } else {
                nodes.insert(node, neighbours);
            };
        }

        while nodes.len() > 1 {
            nodes = remove_edge(nodes);
        }
        format!("{}", nodes.keys().next().unwrap())
    }

    fn part_two(&self, input: &str) -> String {
        let content = read_file_lines(input);
        let mut nodes: HashMap<i32, Vec<i32>> = HashMap::new();
        for line in content {
            let a = line.split("-").collect::<Vec<&str>>();
            let node = a.first().unwrap().parse::<i32>().unwrap();
            let neighbours_str = a.last().unwrap();
            let neighbours = if neighbours_str.contains(",") {
                neighbours_str
                    .split(",")
                    .map(|s| s.parse::<i32>().unwrap())
                    .collect::<Vec<i32>>()
            } else {
                vec![neighbours_str.parse::<i32>().unwrap()]
            };

            for neighbour in neighbours.iter() {
                if let Some(a) = nodes.get_mut(&neighbour) {
                    a.push(node);
                } else {
                    nodes.insert(*neighbour, vec![node]);
                };
            }

            if let Some(a) = nodes.get_mut(&node) {
                a.extend(&neighbours);
            } else {
                nodes.insert(node, neighbours);
            };
        }

        for node in nodes.iter() {
            if node.1.len() == 2 {
                dbg!(&node);
            }
        }

        let node_1 = nodes.get(&1).unwrap();
        let node_2 = nodes.get(&2).unwrap();
        let node_3 = nodes.get(&3).unwrap();
        dbg!(&node_1);
        dbg!(&node_2);
        dbg!(&node_3);

        format!("{}", nodes.keys().next().unwrap())
    }
}

#[cfg(test)]
mod tests {}
