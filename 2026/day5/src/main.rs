use std::collections::HashMap;
use std::fmt::format;
use std::fs::File;
use std::io::prelude::*;

fn main() {
    let mut input = String::new();
    let mut _file = File::open("input").unwrap()
        .read_to_string(&mut input);

    // println!("{}", input);

    let result = second_star(input);

    println!("{}", result);
}

fn first_star(input: String) -> u32 {
    let mut sum: u32 = 0;
    let mut posibilities:HashMap<u32, ()> = HashMap::new();

    // create array of buttons
    // let input: Vec<&str> = input.split(" ").collect();
    let input= input.split(" ");
    
    // test every combination and order of inputs

    // zero buttons is always 0; no need to include in sum

    for b in input.clone() {
        // one button
        let value = 0;
        let output = apply(value, b);

        if add_result(&mut posibilities, output) {
            sum += output;
        }

        for c in input.clone() {
            // two buttons
            let mut value = 0;

            value = apply(value, b);
            let output = apply(value, c);

            if add_result(&mut posibilities, output) {
                sum += output;
            }

            for d in input.clone() {
                // three buttons
                let mut value = 0;

                value = apply(value, b);
                value = apply(value, c);
                let output = apply(value, d);

                if add_result(&mut posibilities, output) {
                    sum += output;
                }
            }
        }
    }

    println!("{:?}", posibilities);
    sum
}

fn second_star(input: String) -> u32 {
    let mut sum: u32 = 0;
    let mut posibilities:HashMap<u32, ()> = HashMap::new();
        
    println!("Starting second star");

    // create array of buttons
    let input: std::str::Split<'_, &str>= input.split(" ");

    sum = build_branch(&input, &mut posibilities, sum);

    sum
}

fn build_branch(ops: &std::str::Split<'_, &str>, posibilities: &mut HashMap<u32, ()>, value: u32) -> u32 {
    let mut sum = 0;

    println!("Starting new branch, value: {}", value);

    // For each availible operation, try creating a branch
    for b in ops.clone() {
        print!("{} ", b);
        let output = apply(value, b);
        println!("This node's output is {}", output);

        // "apply" only works if the result is <= 4 characters. otherwise this is a dead end
        if output.to_string().len() <= 4 {
            if add_result(posibilities, output) {
                sum += output;
                // If this is a new number, create a branch
                sum += build_branch(ops, posibilities, output);
            }
        }
    }

    sum
}

// Adds the value to the map if it doesn't already exist. 
// Returns true if the value didn't exist before
fn add_result(map: &mut HashMap<u32, ()>, value: u32) -> bool{
    let output = !map.contains_key(&value);
    if output {
        map.insert(value, ());
    }

    output
}

fn apply(value: u32, button: &str) -> u32{
    let buttons: Vec<char> = button.chars().collect();
    if buttons[1] == '*' {
        let mult = buttons[2].to_digit(10).unwrap();
        return value * mult;
    } else if buttons[1] == '/' {
        let div = buttons[2].to_digit(10).unwrap();
        return value / div;
    } else if buttons[2] == '-' {
        let old = buttons[1].to_digit(10).unwrap();
        let new = buttons[4].to_digit(10).unwrap();
        return replace(value, old as u8, new as u8);
    } else if buttons[1] == 'o' {
        return octal(value);
    } else if buttons[1] == 'b' {
        return bksp(value);
    } else {
        // this is just a number
        let mut string = value.to_string();
        string.push(buttons[1]);
        return string.parse::<u32>().unwrap();
    }
}

fn replace(input: u32, old: u8, new: u8) -> u32 {
    let string = input.to_string();
    let string = string.replace(&old.to_string(), &new.to_string());
    return string.parse::<u32>().unwrap();
}

fn bksp(input: u32) -> u32 {
    return input/10;
}

fn octal(input: u32) -> u32{
    let string = format!("{:o}", input);
    return string.parse::<u32>().unwrap();
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_1() {
        let input = 3141;
        let output = replace(input, 1, 2);
        assert_eq!(output, 3242);
    }

    #[test]
    fn bksp_1() {
        let input = 3141;
        let output = bksp(input);
        assert_eq!(output, 314);
    }

    #[test]
    fn octal_1() {
        let input = 3141;
        let output = octal(input);
        assert_eq!(output, 6105);
    }

    #[test]
    fn first_1() {
        let input = String::from( "[9] [*9] [/2] [1->9] [oct] [bksp]");
        let result = first_star(input);
        assert_eq!(result, 4268);
    }

    #[test]
    fn second_1() {
        let input = String::from( "[9] [*9] [/2] [1->9] [oct] [bksp]");
        let result = second_star(input);
        assert_eq!(result, 35332647);
    }
}