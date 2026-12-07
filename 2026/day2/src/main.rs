use std::fs::File;
use std::io::prelude::*;

fn main() {
    let mut input = String::new();
    let mut _file = File::open("input").unwrap()
        .read_to_string(&mut input);

    println!("{}", input);

    second(input);
}

fn second(input: String) {
    let mut chars: Vec<char> = input.chars().collect();
    
    let counts = get_counts(chars);
    println!("{:?}", counts);

    let mut distance_to_next = 5;

    let mut sum = counts[0] * 6;
    if counts[5] > 0 {
        sum += (distance_to_next+ ((counts[5] - 1) * 6));
        distance_to_next = 5;
    }
    else {
        distance_to_next -= 1;
    }

    if counts[4] > 0 {
        sum += (distance_to_next+ ((counts[4] - 1) * 6));
        distance_to_next = 5;
    }
    else {
        distance_to_next -= 1;
    }

    if counts[3] > 0 {
        sum += (distance_to_next+ ((counts[3] - 1) * 6));
        distance_to_next = 5;
    }
    else {
        distance_to_next -= 1;
    }

    if counts[2] > 0 {
        sum += (distance_to_next+ ((counts[2] - 1) * 6));
        distance_to_next = 5;
    }
    else {
        distance_to_next -= 1;
    }

    if counts[1] > 0 {
        sum += (distance_to_next+ ((counts[1] - 1) * 6));
        distance_to_next = 5;
    }
    else {
        distance_to_next -= 1;
    }

    println!("{}", sum);
}

fn first(input: String) {
    let mut chars = input.chars();
    let mut last: char = 'r';
    let mut sum: u32 = 0;

    for letter in chars {
        if letter.is_alphabetic() {
            println!("{} {}", last, &letter);
            sum += get_distance_to(&letter, &mut last);
            println!("{}", sum);
        }
    }

    println!("{}", sum);
}

fn get_counts(input: Vec<char>) -> Vec<u32> {
    let ordering: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut output: Vec<u32> = vec![0; ordering.len()];
    
    for i in input {
        for j in 0..ordering.len() {
            if i == ordering[j] {
                output[j] += 1;
            }
        }
    }

    output
}

fn get_distance_to(next: &char, last: &mut char) -> u32 {
    let ordering: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut start: u32 = 0;
    let mut end: u32 = 0;

    for i in 0..ordering.len() {
        if ordering[i] == *last {
            start = i as u32;
            print!("{} ", start);
            break;
        }
    }

    for i in 0..ordering.len() {
        if ordering[i] == *next {
            end = i as u32;
            print!("{} ", end);
            break;
        }
    }

    if start > end {
        end += ordering.len() as u32;
    }
    
    let mut sum = end - start;
    if sum == 0 {
        sum = 6;
    }
    println!("{}", sum);

    *last = *next;
    sum
}
