
use std::fs::File;
use std::io::prelude::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use std::mem;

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
    up: Option<usize>,
    right: Option<usize>,
    down: Option<usize>,
    left: Option<usize>,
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

    let mut node_vec = Vec::new();

    //starting with the bottom-left corner, find up and right for each node
    println!("CORNER {} has neighbors {:?}", corner_id, nodes.get(&corner_id).unwrap().connections);
    let new_node = add_node(corner_id, &mut node_vec);
    // and connect them
    node_vec[new_node].up = Some(add_node(nodes.get(&corner_id).unwrap().connections[0], &mut node_vec));
    let up_idx = node_vec[new_node].up.unwrap();
    node_vec[up_idx].down = Some(new_node);
    node_vec[new_node].right = Some(add_node(nodes.get(&corner_id).unwrap().connections[1], &mut node_vec));
    let right_idx = node_vec[new_node].right.unwrap();
    node_vec[right_idx].left = Some(new_node);

    // Next, find the upper-right node
    let mut up_connections = nodes.get(&node_vec[node_vec[new_node].up.unwrap()].id).unwrap().connections.clone();
    println!("UP - node {} has neighbors {:?}", node_vec[node_vec[new_node].up.unwrap()].id, up_connections.clone());
    let mut right_connections = nodes.get(&node_vec[node_vec[new_node].right.unwrap()].id).unwrap().connections.clone();
    println!("RI - node {} has neighbors {:?}", node_vec[node_vec[new_node].right.unwrap()].id, right_connections.clone());

    let mut next_connection= None;
    for up_next in up_connections {
        // ignore the current node
        if up_next == node_vec[new_node].id {
            continue;
        }

        // Find this up neighbor in right's neighbors
        for right_next in &right_connections { 
            if right_next == &up_next {
                next_connection = Some(up_next);
                break;
            }
        }
    };

    // connect the upper-right node
    node_vec[up_idx].right = Some(add_node(next_connection.unwrap(), &mut node_vec));
    let up_right_idx = node_vec[up_idx].right.unwrap();
    node_vec[up_right_idx].left = Some(up_idx);
    node_vec[right_idx].up = Some(up_right_idx);
    node_vec[up_right_idx].down = Some(right_idx);

    let mut next_node = node_vec[new_node].up.unwrap();
    let mut top_right_corner: Option<usize> = None;
    // for each column...
    loop {
        // repeat, going up
        loop {
            println!("LOOP for {:?}", node_vec[next_node].id);
            if nodes.get(&node_vec[next_node].id).unwrap().connections.len() == 3 {
                let connections = nodes.get(&node_vec[next_node].id).unwrap().connections.iter();
                for i in connections {
                    println!("decide which one is up - {:?}", i);
                    if (node_vec[next_node].down.is_none() || node_vec[next_node].down.is_some_and(|n| node_vec[n].id != *i)) &&
                        (node_vec[next_node].right.is_none() || node_vec[next_node].right.is_some_and(|n| node_vec[n].id != *i)) &&
                        (node_vec[next_node].left.is_none() || node_vec[next_node].left.is_some_and(|n| node_vec[n].id != *i)) {
                        next_up = Some(*i);
                    }
                }
            }
            if nodes.get(&node_vec[next_node].id).unwrap().connections.len() > 3 {
                println!("LOOP for {:?}", node_vec[next_node]);
                // find the connections to this node
                let connections = nodes.get(&node_vec[next_node].id).unwrap().connections.iter();

                // decide which one is up, if there isn't an up already
                if node_vec[next_node].up.is_none() {
                    let mut next_up: Option<u32> = None;
                    for i in connections {
                        println!("decide which one is up - {:?}", i);
                        if (node_vec[next_node].down.is_none() || node_vec[next_node].down.is_some_and(|n| node_vec[n].id != *i)) &&
                            (node_vec[next_node].right.is_none() || node_vec[next_node].right.is_some_and(|n| node_vec[n].id != *i)) &&
                            (node_vec[next_node].left.is_none() || node_vec[next_node].left.is_some_and(|n| node_vec[n].id != *i)) {
                            next_up = Some(*i);
                        }
                    }

                    // Assign them
                    node_vec[next_node].up = Some(add_node(next_up.unwrap(), &mut node_vec));
                    let up_idx = node_vec[next_node].up.unwrap();
                    node_vec[up_idx].down = Some(next_node);
                }
                let up_idx = node_vec[next_node].up.unwrap();
                let right_idx = node_vec[next_node].right.unwrap();

                // decide the top-right, assuming we aren't on the last column
                if node_vec[next_node].right.is_some() {
                    println!("node {} is up-right", node_vec[node_vec[next_node].up.unwrap()].id);
                    let mut up_connections = nodes.get(&node_vec[node_vec[next_node].up.unwrap()].id).unwrap().connections.clone();
                    let mut right_connections = nodes.get(&node_vec[node_vec[next_node].right.unwrap()].id ).unwrap().connections.clone();

                    let mut next_connection= None;
                    for up_next in up_connections {
                        // ignore the current node
                        if up_next == node_vec[new_node].id {
                            continue;
                        }

                        // Find this up neighbor in right's neighbors
                        for right_next in &right_connections { 
                            if right_next == &up_next {
                                next_connection = Some(up_next);
                                break;
                            }
                        }
                    };

                    // Assign it
                    node_vec[up_idx].right = Some(add_node(next_connection.unwrap(), &mut node_vec));
                    let up_right_idx = node_vec[up_idx].right.unwrap();
                    node_vec[up_right_idx].left = node_vec[next_node].up;
                    node_vec[right_idx].up = node_vec[up_idx].right;
                    node_vec[up_right_idx].down = node_vec[next_node].right;
                }
            } else {
                // This is the top node in this column, so we can break
                break;
            }

            // increment next node
            next_node = node_vec[next_node].up.unwrap();
        }

        // We reached the top, go to the bottom node of the next column
        if top_right_corner == None {
            top_right_corner = Some(next_node);
        }
        if node_vec[next_node].right.is_some() {
            while node_vec[next_node].down.is_some() {
                next_node = node_vec[next_node].down.unwrap();
            }
            next_node = node_vec[next_node].right.unwrap();
        } else {
            // we have reached the end; the net is finished
            break;
        }
        // We must set the right member of this node before the next loop starts
        // find the connections to this node
        let connections = nodes.get(&node_vec[next_node].id).unwrap().connections.clone();

        if connections.len() > 2 {
            // decide which one is right
            let mut next_up: Option<u32> = None;
            for i in connections {
                println!("decide which one is up - {:?}", i);
                if (node_vec[next_node].down.is_none() || node_vec[next_node].down.is_some_and(|n| node_vec[n].id != i)) &&
                    (node_vec[next_node].right.is_none() || node_vec[next_node].right.is_some_and(|n| node_vec[n].id != i)) &&
                    (node_vec[next_node].left.is_none() || node_vec[next_node].left.is_some_and(|n| node_vec[n].id != i)) {
                    next_up = Some(i);
                }
            }
            // Assign them
            let right_idx = add_node(next_up.unwrap(), &mut node_vec);
            node_vec[next_node].right = Some(right_idx);
            node_vec[right_idx].left = Some(next_node);
        }
    }
    println!("{:?}", node_vec);

    // Print out the net
    let mut next_node = top_right_corner.unwrap();
    let mut columns: usize = 0;
    let mut columns_done = false;
    // For each row
    loop {

        let mut starting_node = next_node;
        // for each column
        loop {
            if node_vec[next_node].right.is_some() {
                print!("{}-", node_vec[next_node].id);
                if !columns_done {columns += 1;}
                next_node = node_vec[next_node].right.unwrap()
            } else {
                print!("{}\n", node_vec[next_node].id);
                if !columns_done {columns += 1;}
                break;
            }
        }
        columns_done = true;
        if node_vec[starting_node].down.is_some() {
            for i in 1..=columns {
                if i == columns {
                    print!("|\n");
                } else {
                    print!("| ");
                }
            }
            next_node = node_vec[starting_node].down.unwrap()
        } else {
            break;
        }
    }

    (x, y)
}

fn add_node(input: u32, list: &mut Vec<Node2>) -> usize {

    println!("Adding node {}", input);
    let list_idx = list.len();

    list.push(Node2::new(input));

    list_idx
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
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
        assert_eq!(output, (0,0));
    }

}