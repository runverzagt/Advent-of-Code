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

fn first_star(input: String) -> usize {
    let mut sum: usize = 0;

    for barcode in input.lines() {
        sum += count_instructions(barcode);
    }
    

    println!("{}", sum);
    return sum
}

fn second_star(input: String) -> usize {
    let input = input.replace("\n", "");

    count_instructions(&input)
}

fn count_instructions(barcode: &str) -> usize {
    println!("{}", barcode);
    let barcode: Vec<char> = barcode.chars().collect();
    let mut shortest: usize = barcode.len();

    // start with a loop of n, and go down from there
    for loop_length in (1..barcode.len()).rev() {
        print!("{}", loop_length);

        // see if a loop of this length is possible
        let mut works: bool = false;

        // find what each letter in this loop would need to be
        for index in 0..=loop_length {
            // Keep track of possible characters for this index
            let mut possibility: Option<char> = None;

            // See what contraints on each letter is
            let mut check_index = index;
            let char_result = loop {
                let this_char = barcode[check_index];
                if possibility == None {
                    print!(" {}", this_char);
                    possibility = Some(this_char);
                } else if this_char == '?' {
                    // This could be whatever, just skip over it
                } else if this_char != '?' {
                    if possibility.unwrap() == '?' {
                        // This doesn't conflict, so update the possibility
                        possibility = Some(this_char);
                    } else if this_char == possibility.unwrap() {
                        // This doesn't conflict and no need to update
                    } else {
                        // In this case, we have a conflict
                        print!(" {} FAILED\n", this_char);
                        break None
                    }
                }

                check_index += loop_length;

                // see if we have reached the end of the barcode
                if check_index >= barcode.len() {
                    // If we reached the end without finding a conflict, then there are no conflicts
                    break Some(())
                }
            };

            // if there are no posibilities, then this length is impossible
            if char_result == None {
                break;
            }
            if index == loop_length {
                works = true;
            }
        }
        
        // If this length works, save it as the new shortest
        if works {
            shortest = loop_length;
        } else {
            // Otherwise, try the next
        }
        print!("\n");
    }

    shortest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_1() {
        let input = String::from( "rgbrgbrgbr");
        let result = first_star(input);
        assert_eq!(result, 3);
    }

    #[test]
    fn first_2() {
        let input = String::from( "?rv");
        let result = first_star(input);
        assert_eq!(result, 2);
    }

    #[test]
    fn first_3() {
        let input = String::from( "o??v???y");
        let result = first_star(input);
        assert_eq!(result, 5);
    }

    #[test]
    fn first_4() {
        let input = String::from( "??bg?v??");
        let result = first_star(input);
        assert_eq!(result, 4);
    }

    #[test]
    fn first_5() {
        let input = String::from( "??b?????");
        let result = first_star(input);
        assert_eq!(result, 1);
    }

    #[test]
    fn second_1() {
        let input = String::from( "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
");
        let result = second_star(input);
        assert_eq!(result, 16);
    }
}