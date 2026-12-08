
use std::fs::File;
use std::io::prelude::*;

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