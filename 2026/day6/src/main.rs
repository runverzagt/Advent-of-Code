
use std::fs::File;
use std::hash::Hash;
use std::io::prelude::*;
use std::collections::HashMap;

#[derive(Clone)]
struct Node {
    id: u32,
    connections: Vec<u32>,
    distance_to_edge: Option<u32>,
}

impl Node {
    pub fn new(id: u32) -> Self {
        Node {
            id: id,
            connections: Vec::new(),
            distance_to_edge: None,
        }
    }

    fn add_connection(&mut self, link: u32) {
        self.connections.push(link);
    }

    fn num_connections(&self) -> usize {
        self.connections.len()
    }
}

fn main() {
    let mut input = String::new();
    let mut _file = File::open("input").unwrap()
        .read_to_string(&mut input);

    // println!("{}", input);

    let result = first_star(input);

    println!("{}", result);
}

fn first_star(input: String) -> u32 {
    let center: u32;

    let mut nodes: HashMap<u32, Node> = HashMap::new();

    // create the nodes
    for line in input.lines() {
        let mut parts = line.split("-");
        let source = parts.next().unwrap().parse::<u32>().unwrap();
        let dest = parts.next().unwrap().split(",").map(|i| i.parse::<u32>().unwrap());

        nodes.insert(source, Node::new(source));
        for n in dest {
            // add a connection to this node
            if let Some(x) = nodes.get_mut(&source) {
                let mut temp = x.clone();
                temp.add_connection(n);
                *x = temp;
            }

            // add a connection to the other node
            if nodes.contains_key(&n) {
                if let Some(x) = nodes.get_mut(&n) {
                    let mut temp = x.clone();
                    temp.add_connection(source);
                    *x = temp;
                }
            } else {
                let mut temp = Node::new(source);
                temp.add_connection(source);
                nodes.insert(n, temp);
            }
        }
    }

    // find edges
    for node in nodes.clone().values() {
        // check for corners and edges
        if node.connections.len() == 2 || node.connections.len() == 3 {
            if let Some(x) = nodes.get_mut(&node.id) {
                let mut temp = x.clone();
                temp.distance_to_edge = Some(0);
                *x = temp;
            }
            continue;
        }
        for neighbor in node.connections.clone() {
            if nodes.get(&neighbor).unwrap().connections.len() == 3 {
                if let Some(x) = nodes.get_mut(&node.id) {
                    let mut temp = x.clone();
                    temp.distance_to_edge = Some(1);
                    *x = temp;
                }
            }
        }
    }

    // Calculate remaining distances
    loop {
        let mut done = true;

        for node in nodes.clone().values() {
            // check the distance value of its neighbors 
            for neighbor in node.connections.clone() {
                match nodes.get(&neighbor).unwrap().distance_to_edge {
                    None    => {}
                    Some(x_dist) => {
                        if node.distance_to_edge.is_some() && node.distance_to_edge.unwrap() > x_dist+1 {
                            if let Some(x) = nodes.get_mut(&node.id) {
                                let mut temp = x.clone();
                                temp.distance_to_edge = Some(x_dist+1);
                                *x = temp;
                            }
                        }
                    }
                }
            }
        }

        if done {
            break;
        }
    }

    // find which one has the highest distance

    center
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_1() {
        let input = String::from("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3");
        let output = first_star(input);
        assert_eq!(output, 6);
    }
}