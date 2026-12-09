
use std::fs::File;
use std::io::prelude::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
struct Node {
    id: u32,
    distance_to_edge: Option<u32>,
    connections: Vec<u32>,
}

impl Node {
    pub fn new(id: u32) -> Self {
        Node {
            id: id,
            distance_to_edge: None,
            connections: Vec::new(),
        }
    }

    fn add_connection(&mut self, link: u32) {
        self.connections.push(link);
    }
}

#[derive(Clone, Debug)]
struct Node2 {
    id: u32,
    up: Option<Arc<Mutex<Node2>>>,
    down: Option<Arc<Mutex<Node2>>>,
    left: Option<Arc<Mutex<Node2>>>,
    right: Option<Arc<Mutex<Node2>>>,
}

impl Node2 {
    fn new(id: u32) -> Self {
        Node2 {
            id: id,
            up: None,
            right: None,
            down: None,
            left: None,
        }
    }
}

fn main() {
    let mut input = String::new();
    let mut _file = File::open("input").unwrap()
        .read_to_string(&mut input);

    // println!("{}", input);

    let result = second_star(input);

    println!("{:?}", result);
}

fn first_star(input: String) -> u32 {
    let mut center: u32 = 0;

    let mut nodes = create_nodes(input);

    let nodes = calc_distances(nodes);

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

fn create_nodes(input: String) -> HashMap<u32, Node> {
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

    nodes
}

fn calc_distances(mut nodes: HashMap<u32, Node>) -> HashMap<u32, Node> {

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

    nodes
}

fn second_star(input: String) -> (u32, u32) {
    let x = 0;
    let y = 0;

    let mut nodes = create_nodes(input);

    // find corner
    let mut nodes_iter = nodes.values();
    let corner_id = loop {
        let temp = nodes_iter.next().unwrap();
        if temp.connections.len() == 2 {
            break temp.id
        }
    };

    //starting with the corner, find up and right for each node
    let mut starting_id = corner_id;
    let mut new_node = Arc::new(Mutex::new(Node2::new(starting_id)));

    new_node.lock().unwrap().up = Some(Arc::new(Mutex::new(Node2::new(nodes.get(&starting_id).unwrap().connections[0]))));
    new_node.lock().unwrap().right = Some(Arc::new(Mutex::new(Node2::new(nodes.get(&starting_id).unwrap().connections[1]))));

    let mut up_connections = nodes.get(&new_node.lock().unwrap().up.unwrap().lock().unwrap().id).unwrap().connections.iter();
    let mut right_connections = nodes.get(&new_node.lock().unwrap().right.unwrap().lock().unwrap().id).unwrap().connections.iter();

    let next_connection = loop{
        let up_next = *up_connections.next().unwrap();
        if loop { if up_next == *right_connections.next().unwrap() {break true;}} {
            break up_next;
        }
    };

    new_node.lock().unwrap().up.unwrap().lock().unwrap().right = Some(Arc::new(Mutex::new(Node2::new(next_connection))));
    new_node.lock().unwrap().right.unwrap().lock().unwrap().up = new_node.lock().unwrap().up.unwrap().lock().unwrap().right.clone();
    new_node.lock().unwrap().up.unwrap().lock().unwrap().down = Some(new_node.clone());

    let mut next_node = new_node;
    // repeat, going up
    loop {
        let mut next_node = next_node.lock().unwrap().up.unwrap();

        if nodes.get(&next_node.lock().unwrap().id).unwrap().connections.len() > 2 {
            // find the connections to this node
            let mut connections = nodes.get(&next_node.lock().unwrap().id).unwrap().connections.iter();
            let mut next_up: &u32;
            let mut next_right: &u32;
            for i in connections {
                if nodes.get(i).unwrap().connections.len() == 3 {
                    if next_node.lock().unwrap().down.unwrap().lock().unwrap().id != *i {
                        next_up = i;
                    }
                } else {
                    next_right = i;
                }
            }

            // decide which one is up
            new_node.lock().unwrap().up.unwrap().lock().unwrap().right = Some(Arc::new(Mutex::new(Node2::new(next_connection))));
            // and make right the other
            // assign the top-right
            next_node.up = Some(Arc::new(Node2::new(nodes.get(&starting_id).unwrap().connections[0])));
            next_node.right = Some(Arc::new(Node2::new(nodes.get(&starting_id).unwrap().connections[1])));

            let mut up_connections = nodes.get(&next_node.up.as_ref().unwrap().id).unwrap().connections.iter();
            let mut right_connections = nodes.get(&next_node.right.as_ref().unwrap().id).unwrap().connections.iter();
        } else {
            // This is the top node in this column. 
            break;
        }
    }

    (x, y)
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

    #[test]
    fn second_1() {
        let input = String::from("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3");
        let output = second_star(input, );
        assert_eq!(output, 6);
    }

}