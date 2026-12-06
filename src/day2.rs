use crate::utils::utils::read_file;

pub fn main() {
    let command_list: String = read_file("input_day2.txt").unwrap();
    let mut command_list_vec: Vec<String> = command_list
        .chars()
        .filter(|c| *c != '\n' && *c != '\r')
        .map(|s| s.to_string())
        .collect();


    let waypoint = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv"
        .split("")
        .filter(|c| *c != "" && *c != "\n" && *c != "\r")
        .collect::<Vec<&str>>();

    println!("Command list length: {:?}", command_list_vec.len());
    println!("Waypoint length: {:?}", waypoint.len());

    // calculate_steps(command_list_vec, waypoint);
    calculate_farthest_steps(command_list_vec, waypoint);
}

fn calculate_steps(command_list: Vec<String>, waypoint: Vec<&str>) {
    let mut current_index = 0;
    let mut total_steps = 0;

    for char in command_list {
        let steps = distance_circular(&waypoint, current_index, &char);

        match steps {
            Some(distance) => {
                let next_index = (current_index + distance) % waypoint.len();
                total_steps += distance;
                current_index = next_index;

                println!(
                    "Found  '{}' at index {}, steps: {}, total: {}",
                    char, next_index, distance, total_steps
                );
            }
            None => println!("Character not found: {char}"),
        }
    }

    println!("Total steps: {total_steps}");
}

fn distance_circular(
    waypoint: &[&str],
    start: usize,
    letter: &str,
) -> Option<usize> {
    if waypoint.is_empty() {
        return None;
    }

    for offset in 1..waypoint.len() {
        let index = (start + offset) % waypoint.len();

        if waypoint[index] == letter {
            return Some(offset);
        }
    }

    None
}

fn calculate_farthest_steps(
    mut command_list: Vec<String>,
    waypoint: Vec<&str>,
) {
    let mut current_index = 0;
    let mut total_steps = 0;
    let mut reordered = Vec::<String>::new();

    while !command_list.is_empty() {
        let mut best_position: Option<usize> = None;
        let mut best_character: Option<String> = None;
        let mut best_distance: Option<usize> = None;

        for (position, character) in command_list.iter().enumerate() {
            if let Some(distance) =
                nearest_circular_distance(&waypoint, current_index, character)
            {
                if best_distance.is_none()
                    || distance > best_distance.unwrap()
                {
                    best_distance = Some(distance);
                    best_character = Some(character.clone());
                    best_position = Some(position);
                }
            }
        }

        let position = best_position.unwrap();
        let character = best_character.unwrap();
        let distance = best_distance.unwrap();
        let next_index = (current_index + distance) % waypoint.len();

        println!(
            "Selected '{}', index {} -> {}, distance: {}",
            character, current_index, next_index, distance
        );

        command_list.remove(position);
        reordered.push(character);

        total_steps += distance;
        current_index = next_index;
    }

    println!("Reordered: {}", reordered.concat());
    println!("Total steps: {total_steps}");
}

fn nearest_circular_distance(
    waypoint: &[&str],
    start: usize,
    letter: &str,
) -> Option<usize> {
    if waypoint.is_empty() {
        return None;
    }

    for offset in 1..=waypoint.len() {
        let index = (start + offset) % waypoint.len();

        if waypoint[index] == letter {
            return Some(offset);
        }
    }

    None
}