
use std::fs::File;
use std::io::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Debug)]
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
        // println!("{} {:?}", self.id, self.connections);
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
    let mut center: u32 = 0;

    let mut nodes: HashMap<u32, Node> = HashMap::new();

    // create the nodes
    println!("Creating nodes");
    for line in input.lines() {
        let mut parts = line.split("-");
        let source = parts.next().unwrap().parse::<u32>().unwrap();
        let dest = parts.next().unwrap().split(",").map(|i| i.parse::<u32>().unwrap());

        // Add the new node, if it doesn't exist already
        if !nodes.contains_key(&source) {
            nodes.insert(source, Node::new(source));
        }

        for n in dest {
            // add a connection to this node
            // println!("linking {} to {}", source, n);
            if let Some(x) = nodes.get_mut(&source) {
                let mut temp = x.clone();
                temp.add_connection(n);
                *x = temp;
            }
            // dbg!(nodes.get(&source));

            // add a connection to the other node
            // println!("linking {} to {}", n, source);
            if nodes.contains_key(&n) {
                if let Some(x) = nodes.get_mut(&n) {
                    let mut temp = x.clone();
                    temp.add_connection(source);
                    *x = temp;
                }
            } else {
                let mut temp = Node::new(n);
                temp.add_connection(source);
                nodes.insert(n, temp);
            }
            // dbg!(nodes.get(&n));
        }
    }

    // find edges
    println!("Finding edges");
    for node in nodes.clone().values() {
        // check for corners and edges
        if node.connections.len() == 2 || node.connections.len() == 3 {
            if let Some(x) = nodes.get_mut(&node.id) {
                let mut temp = x.clone();
                temp.distance_to_edge = Some(0);
                *x = temp;
                // println!("{} has distance {}", x.id, x.distance_to_edge.unwrap());
            }
            continue;
        }
    }

    // Calculate remaining distances
    println!("Calculating distances");
    loop {
        let mut done: bool = true;
        // println!(" ");

        for node in nodes.clone().values() {
            // check the distance value of its neighbors 
            // println!("id {} has neighbors {:?}", node.id, node.connections);
            for neighbor in node.connections.clone() {
                // println!("id {} has distance {:?}", neighbor, nodes.get(&neighbor).unwrap().distance_to_edge);
                match nodes.get(&neighbor).unwrap().distance_to_edge {
                    None    => { done = false; }
                    Some(x_dist) => {
                        // If this node has no distance, we can at least give it one now
                        if node.distance_to_edge.is_none() {
                            if let Some(x) = nodes.get_mut(&node.id) {
                                let mut temp = x.clone();
                                temp.distance_to_edge = Some(x_dist+1);
                                *x = temp;
                                // println!("{} has distance {}", x.id, x.distance_to_edge.unwrap());
                                done = false;
                            }
                        }

                        // If this node already has a distance, see if this neighbor is closer
                        if node.distance_to_edge.is_some() && node.distance_to_edge.unwrap() > x_dist+1 {
                            if let Some(x) = nodes.get_mut(&node.id) {
                                let mut temp = x.clone();
                                temp.distance_to_edge = Some(x_dist+1);
                                *x = temp;
                                // println!("{} has distance {}", x.id, x.distance_to_edge.unwrap());
                                done = false;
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
    println!("Finding highest");
    let mut highest = 0;

    for node in nodes.values() {
        if node.distance_to_edge.unwrap() > highest {
            center = node.id;
            highest = node.distance_to_edge.unwrap();
            println!("New furthest: {} at a distance of {}", center, highest);
        }
    }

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