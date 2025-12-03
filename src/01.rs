/*
The dial starts by pointing at 50.
The dial is rotated L68 to point at 82; during this rotation, it points at 0 once.
The dial is rotated L30 to point at 52.
The dial is rotated R48 to point at 0.
The dial is rotated L5 to point at 95.
The dial is rotated R60 to point at 55; during this rotation, it points at 0 once.
The dial is rotated L55 to point at 0.
The dial is rotated L1 to point at 99.
The dial is rotated L99 to point at 0.
The dial is rotated R14 to point at 14.
The dial is rotated L82 to point at 32; during this rotation, it points at 0 once.

*/

use std::fs;

fn move_dial(instruction: &str, current_position: i32) -> (i32, i32) {
    let instruction = String::from(instruction);

    let mut turns: i32 = 0;
    let mut multiplier = 1;

    let direction = &instruction[..1];
    let steps: i32 = instruction[1..].parse().expect("Not a number");
    if direction == "L" {
        multiplier = -1;
    }

    if current_position == 0 && steps < 0 {
        turns -= 1;
    }

    let mut final_position = current_position;

    for _ in 0..steps {
        final_position = final_position + multiplier;

        final_position = final_position % 100;

        if final_position == 0 {
            turns += 1;
        }
    }

    return (final_position, turns);
}

pub fn main() {
    let text = fs::read_to_string("src/inputs/01.txt").expect("This should be the challenge input");

    let instructions: Vec<&str> = text.lines().collect();
    let mut turns: i32;
    let mut current_position: i32 = 50;
    let mut final_turns: i32 = 0;

    for instruction in instructions {
        (current_position, turns) = move_dial(instruction, current_position);

        final_turns += turns;
    }

    println!("The amount of zeros was: {final_turns}");
}
