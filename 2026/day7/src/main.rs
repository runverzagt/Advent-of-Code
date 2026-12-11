use std::fs::File;
use std::io::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Coord {
    x: i32,
    y: i32,
}

impl Coord {
    fn new (x: i32, y: i32 ) -> Self {
        Coord { x:x, y:y }
    }
}

#[derive(Debug, Clone)]
struct PointData {
    name: String,
    coord: Option<Coord>,
    second_point_name: Option<String>
}

impl PointData {
    fn new (name: &str ) -> Self {
        PointData {
            name: name.to_string(),
            coord: None,
            second_point_name: None,
        }
    }
}

fn main() {
    let mut input = String::new();
    let mut _file = File::open("input").unwrap()
        .read_to_string(&mut input);

    let search_string = "X";
    let result = first_star(input, search_string);

    println!("{} - {},{}", search_string, result.x, result.y);
    println!("{:?}", result);
}

fn first_star(input: String, search_string: &str) -> Coord {
    let mut output = Coord::new(0, 0);

    let mut point_list: HashMap<&str, PointData> = HashMap::new();  // Used to hold all the points
    let mut hint_list: HashMap<&str, PointData> = HashMap::new();  // Used to hold all the hints
    let mut name_list: Vec<&str> = Vec::with_capacity(input.lines().count());   // Used to store the names, for easy looping later

    // read each line
    for line in input.lines() {
        // split it into words
        let mut words = line.split(" ") ;

        // first word is the ID
        let name = words.next().unwrap();
        point_list.insert(name, PointData::new(name));
        name_list.push(name);
        println!("point: {:?}", point_list.get(name));

        // second word is always 'is'
        _ = words.next();

        match words.next().unwrap() {
            // if third word is at, this is an assignmet
            "at"        => point_list.get_mut(name).unwrap().coord = Some(extract_coord_from_string(words.next().unwrap())),
            // if it's between, then this is a hint
            "between"   => {
                hint_list.insert(name, PointData::new(words.next().unwrap()));
                // next word is always "and"
                _ = words.next();
                hint_list.get_mut(name).unwrap().second_point_name = Some(words.next().unwrap().to_string());
            }
            // otherwise, it's a coordinate hint
            third_word  => {
                // next word is always "from"
                _ = words.next();
                hint_list.insert(name, PointData::new(words.next().unwrap()));
                hint_list.get_mut(name).unwrap().coord = Some(extract_coord_from_string(third_word));
                println!("hint: {:?}", hint_list.get(name));
            }
        }
    }

    println!("\nSorting through hints");
    let mut loop_iterations = 0;
    // Now, keep looping through all the names, and finding the coords for any that are missing
    loop {
        loop_iterations += 1;
        let mut done = true;
        for name in name_list.iter() {
            if point_list.get(*name).unwrap().coord.is_none() {
                // check for a hint
                if let Some(hint) = hint_list.get(name){
                    // println!("Checking point: {:?}", hint.name);
                    // See if we know about this hint's point. if we don't, it's not worth investigating
                    if point_list.get(hint.name.as_str()).is_none() {
                        continue;
                    }
                    // check if it's a coordinate hint
                    if let Some(hint_coord) = &hint.coord {
                        // see if we know the coord of the indicated point
                        if let Some(coord1) = &point_list.get(hint.name.as_str()).unwrap().coord {
                            // then we can determine the coord of this node
                            let new_x = hint_coord.x + coord1.x;
                            let new_y = hint_coord.y + coord1.y;
                            point_list.get_mut(*name).unwrap().coord = Some(Coord::new(new_x, new_y));
                        } else {
                            // if we can't solve it, then mark as not done. we will run the list again to get closer
                            done = false;
                        }
                    } else if let Some(second_point_name) = &hint.second_point_name {
                        // See if we know about this hint's other point. if we don't, it's not worth investigating
                        if point_list.get(second_point_name.as_str()).is_none() {
                            println!("Passing on point: {:?}", hint.name);
                            continue;
                        }
                        // Verify that we know the coordinates of both the other points
                        if let Some(coord1) = &point_list.get(hint.name.as_str()).unwrap().coord {
                            if let Some(coord2) = &point_list.get(second_point_name.as_str()).unwrap().coord {
                                let new_x = (coord1.x + coord2.x) / 2;
                                let new_y = (coord1.y + coord2.y) / 2;
                                point_list.get_mut(*name).unwrap().coord = Some(Coord::new(new_x, new_y));
                            } else {
                                // if we can't solve it, then mark as not done. we will run the list again to get closer
                                done = false;
                            }
                        } else {
                            // if we can't solve it, then mark as not done. we will run the list again to get closer
                            done = false;
                        }
                    } else {
                        println!("ERROR: Hint {:?} has no coord and no second point!!", hint.name);
                        panic!();
                    }
                } else {
                    println!("ERROR: {:?} has no coord and no hint!!", name);
                    panic!();
                }

            } 
            // See if this point has a hint which needs a coord
            else {
                // If this point DOES have a hint
                if let Some(hint) = hint_list.get(name){
                    // If the hint isn't in the point list, then add it
                    if !point_list.contains_key(hint.name.as_str()) {
                        point_list.insert(&hint.name, PointData::new(&hint.name));
                    }
                    let this_point = point_list.get(*name).unwrap();

                    println!("Backwards search on: {:?}", hint.name);
                    // Find the hint in the point list
                    if let Some(hint_point) = point_list.get(hint.name.as_str()) {
                        // Only bother setting this if necessary
                        if hint_point.coord.is_none() {
                            // Give this hint a coord using the current point's coord
                            if let Some(hint_coord) = &hint.coord {
                                println!("point {} has coord {:?}", this_point.name, this_point.coord.as_ref().unwrap());
                                println!("hint_coord: {:?}", hint_coord);
                                let new_x = this_point.coord.as_ref().unwrap().x - hint_coord.x;
                                let new_y = this_point.coord.as_ref().unwrap().y - hint_coord.y;
                                point_list.get_mut(hint.name.as_str()).unwrap().coord = Some(Coord::new(new_x, new_y));
                            }
                        }
                    }

                    // Now let's do the same thing for the second hint point, if there is one
                    if let Some(second_point_name) = &hint.second_point_name {
                        let second_point_name = second_point_name.as_str();   // I would rather handle it as a string slice

                        // If the second hint point isn't in the point list, then add it
                        if !point_list.contains_key(second_point_name) {
                            point_list.insert(second_point_name, PointData::new(second_point_name));
                        }
                        let this_point = point_list.get(*name).unwrap();

                        // We don't know which point is missing coords, so we have to check both
                        println!("2-point search for: {:?}", hint.name);
                        // Find the hint in the point list
                        if let Some(hint_point) = point_list.get(hint.name.as_str()) {
                            if hint_point.coord.is_none() && point_list.get(second_point_name).unwrap().coord.is_some(){
                                // Give this hint a coord using the current point's coord
                                if let Some(hint_coord) = &hint.coord {
                                    println!("point {} has coord {:?}", this_point.name, this_point.coord.as_ref().unwrap());
                                    println!("hint_coord: {:?}", hint_coord);
                                    let diff_x = this_point.coord.as_ref().unwrap().x - point_list.get(second_point_name).unwrap().coord.as_ref().unwrap().x;
                                    let diff_y = this_point.coord.as_ref().unwrap().y - point_list.get(second_point_name).unwrap().coord.as_ref().unwrap().y;
                                    let new_x = this_point.coord.as_ref().unwrap().x + diff_x;
                                    let new_y = this_point.coord.as_ref().unwrap().y + diff_y;
                                    point_list.get_mut(hint.name.as_str()).unwrap().coord = Some(Coord::new(new_x, new_y));
                                    continue;
                                }
                            }
                        }
                        println!("2-point search for: {:?}", second_point_name);
                        // Find the hint in the point list
                        if let Some(hint_point) = point_list.get(second_point_name) {
                            if hint_point.coord.is_none() && point_list.get(hint.name.as_str()).unwrap().coord.is_some(){
                                // Give this hint a coord using the current point's coord
                                if let Some(hint_coord) = &hint.coord {
                                    println!("point {} has coord {:?}", this_point.name, this_point.coord.as_ref().unwrap());
                                    println!("hint_coord: {:?}", hint_coord);
                                    let diff_x = this_point.coord.as_ref().unwrap().x - point_list.get(hint.name.as_str()).unwrap().coord.as_ref().unwrap().x;
                                    let diff_y: i32 = this_point.coord.as_ref().unwrap().y - point_list.get(hint.name.as_str()).unwrap().coord.as_ref().unwrap().y;
                                    let new_x = this_point.coord.as_ref().unwrap().x + diff_x;
                                    let new_y = this_point.coord.as_ref().unwrap().y + diff_y;
                                    point_list.get_mut(second_point_name).unwrap().coord = Some(Coord::new(new_x, new_y));
                                }
                            }
                        }
                    }
                }
            }
        }
        if point_list.get(search_string).unwrap().coord.is_some() {break;}
    }

    println!("The loop ran for {} iterations", loop_iterations);
    point_list.get(search_string).unwrap().coord.as_ref().unwrap().clone()
}

fn extract_coord_from_string(input: &str) -> Coord{
    let mut subcoords = input.split(',');
    let x1 = subcoords.next().unwrap().parse::<i32>().unwrap();
    let y1 = subcoords.next().unwrap().parse::<i32>().unwrap();
    Coord::new(x1, y1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_1() {
        let mut input = String::new();
        let mut _file = File::open("test_input").unwrap()
            .read_to_string(&mut input);

        let output = first_star(input, "SHOVEL");

        assert_eq!(output.x, 10185);
        assert_eq!(output.y, 13797);
    }
}