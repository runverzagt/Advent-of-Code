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
    // let num_lines = input.lines().count();
    // let line_length = input.lines().next().unwrap().chars().count();
    let grid: Vec<Vec<char>> = input.lines()
                .map(|line| line.chars().collect())
                .collect();
    let num_lines = grid.len();
    let line_length = grid[0].len();

    let mut sum: u32 = 0;

    for line_num in 0..num_lines {
        for char_num in 0..line_length {
            if grid[line_num][char_num] == '#' {
                // find the next #
                for second_char in (char_num+1)..line_length {
                    let sq_size = second_char - char_num;
                    // if the square would extend beyond the end of the file, stop looking
                    if (line_num + sq_size) >= num_lines {
                        break;
                    }
                    if grid[line_num][second_char] == '#' {
                        let second_line = line_num + sq_size;
                        if (grid[second_line][char_num] == '#') && (grid[second_line][second_char] == '#') {
                            // Found one!
                            sum += 1;
                        }
                    }
                }
            }
        }
    }
    sum
}

fn second_star(input: String) -> u32 {
    // let num_lines = input.lines().count();
    // let line_length = input.lines().next().unwrap().chars().count();
    let grid: Vec<Vec<char>> = input.lines()
                .map(|line| line.chars().collect())
                .collect();
    let num_lines = grid.len();
    let line_length = grid[0].len();

    let mut sum: u32 = 0;

    for line_num in 0..num_lines {
        for char_num in 0..line_length {
            if grid[line_num][char_num] == '#' {
                // find the next #
                for second_line in line_num..num_lines {
                    for second_char in (char_num+1)..line_length {
                        let offset = second_line - line_num;
                        let sq_size = (second_char - char_num) + offset;
                        if (second_line+sq_size-offset) >= num_lines {
                            break;
                        }
                        if offset > char_num {
                            break;
                        }
                        // If we found a second #
                        if grid[second_line][second_char] == '#' {
                            // Calculate the size and offset of the square

                            if (grid[line_num+sq_size-offset][char_num-offset] == '#') && (grid[second_line+sq_size-offset][second_char-offset] == '#') {
                                // Found one!
                                sum += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first() {
        //
        
        // 1 Squares
        //
        let input = String::from(
"#...#
.....
.....
.....
#...#"
        );
        let result = first_star(input);
        assert_eq!(result, 1);
        
        let input = String::from(
".#..#
.....
.....
.#..#
....."
        );
        let result = first_star(input);
        assert_eq!(result, 1);
        
        let input = String::from(
".....
.....
.##..
.##..
....."
        );
        let result = first_star(input);
        assert_eq!(result, 1);
        
        let input = String::from(
"#.###
.##.#
##.##
.#.#.
.##.#"
        );
        let result = first_star(input);
        assert_eq!(result, 1);
        
        //
        // 2 Squares
        //
        let input = String::from(
"#...#
.....
..#.#
.....
#.#.#"
        );
        let result = first_star(input);
        assert_eq!(result, 2);
        
        let input = String::from(
"#..#
.##.
.##.
#..#"
        );
        let result = first_star(input);
        assert_eq!(result, 2);
        
        let input = String::from(
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
        );
        let result = first_star(input);
        assert_eq!(result, 2);
        
        let input = String::from(
".##..
.##.#
.....
#.##.
..##."
        );
        let result = first_star(input);
        assert_eq!(result, 2);
        
        //
        // 5 Squares
        //
        let input = String::from(
"#.#.#
.....
#.#.#
.....
#.#.#"
        );
        let result = first_star(input);
        assert_eq!(result, 5);
        
        //
        // 30 Squares
        //
        let input = String::from(
"#####
#####
#####
#####
#####"
        );
        let result = first_star(input);
        assert_eq!(result, 30);
    }

    #[test]
    fn second() {
        //
        // 1 Squares
        //
        let input = String::from(
"#...#
.....
.....
.....
#...#"
        );
        let result = second_star(input);
        assert_eq!(result, 1);
    }
    #[test]
    fn second_2() {

        let input = String::from(
".#...
....#
.....
#....
...#."
        );
        let result = second_star(input);
        assert_eq!(result, 1);
    }
    #[test]
    fn second_3() {
        
        let input = String::from(
"..#..
.....
#...#
.....
..#.."
        );
        let result = second_star(input);
        assert_eq!(result, 1);
    }
    #[test]
    fn second_4() {
        
        let input = String::from(
"....#..
.......
#......
.......
......#
.......
..#...."
        );
        let result = second_star(input);
        assert_eq!(result, 1);
    }
    #[test]
    fn second_5() {
        
        //
        // 6 Squares
        //
        let input = String::from(
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
        );
        let result = second_star(input);
        assert_eq!(result, 6);
    }
    #[test]
    fn second_6() {

        let input = String::from(
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
        );
        let result = second_star(input);
        assert_eq!(result, 6);
    }
    #[test]
    fn second_7() {
        
        //
        // 5 Squares
        //
        let input = String::from(
"#.###
.##.#
##.##
.#.#.
.##.#"
        );
        let result = second_star(input);
        assert_eq!(result, 5);
    }
    #[test]
    fn second_8() {
        
        //
        // 196 Squares
        //
        let input = String::from(
"#######
#######
#######
#######
#######
#######
#######"
        );
        let result = second_star(input);
        assert_eq!(result, 196);

    }
}