use std::fs::File;
use std::io::prelude::*;
use std::panic;

fn main() {
    let mut contents = String::new();
    let mut _file = File::open("input.txt").unwrap()
        .read_to_string(&mut contents);

    // Make an iteratable from the input string
    let list = contents.as_str().split("\n");

    // Create a vector to store the number of instances of each number (it appears the numbers are between 100 and 999)
    let mut scores: Vec<u32> = vec![0; 1000];
    let mut highest: u32 = 0;
    let mut total: u32 = 0;
    let mut ids: Vec<usize> = vec![0; 3];
    let mut j: usize = 0;

    // Determine the instances of each number
    for number in list {
        if !number.is_empty() {
            scores[number.parse::<usize>().unwrap()] += 1;
            if scores[number.parse::<usize>().unwrap()] > highest {
                highest = scores[number.parse::<usize>().unwrap()];
            }
            total += 1;
        }
    }

    // Determine which numbers are most common
    while j < 3 {
        for index in 0..scores.len() {
            if scores[index] == highest {
                ids[j] = index;
                j += 1;
            }
        }
        highest -= 1;
    }

    // Print the results
    println!("{:?}", scores);
    println!("Number of ids: {:?}", total);
    println!("Most common ids: {:?}", ids);
    println!("With  number of occurances: {:?},{:?},{:?}", scores[ids[0]], scores[ids[1]], scores[ids[2]]);
    println!("Result: {:?}", ids[0]*ids[1]*ids[2]);

    let mut j: usize = 0;
    let mut highest: u32 = 1;
    let mut ids: Vec<usize> = vec![0; 3];

    // Determine which numbers are least common
    while j < 3 {
        for index in 0..scores.len() {
            if scores[index] == highest {
                ids[j] = index;
                j += 1;
            }
        }
        highest += 1;
    }
    println!("Most uncommon ids: {:?}", ids);
    println!("With  number of occurances: {:?},{:?},{:?}", scores[ids[0]], scores[ids[1]], scores[ids[2]]);
    println!("Result: {:?}", ids[0]*ids[1]*ids[2]);
}
