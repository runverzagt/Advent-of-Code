use std::collections::HashMap;
use std::fmt::format;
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
    let mut sum: u32 = 0;
    let mut posibilities:HashMap<u32, ()> = HashMap::new();

    // create array of buttons
    // let input: Vec<&str> = input.split(" ").collect();
    let input= input.split(" ");
    
    // test every combination and order of inputs

    // zero buttons is always 0; no need to include in sum

    // one button
    for b in input.clone() {
        let value = 0;
        let output = apply(value, b);
        if !posibilities.contains_key(&output) {
            posibilities.insert(output, ());
            println!("{:?}", output);
            sum += output;
        }
    }

    // two buttons
    for b in input.clone() {
        for c in input.clone() {
            let mut value = 0;

            value = apply(value, b);
            let output = apply(value, c);

            if !posibilities.contains_key(&output) {
                posibilities.insert(output, ());
                sum += output;
            }
        }
    }

    // three buttons
    for b in input.clone() {
        for c in input.clone() {
            for d in input.clone() {
                let mut value = 0;

                value = apply(value, b);
                value = apply(value, c);
                let output = apply(value, d);

                if !posibilities.contains_key(&output) {
                    posibilities.insert(output, ());
                    sum += output;
                }
            }
        }
    }

    println!("{:?}", posibilities);
    sum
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
}