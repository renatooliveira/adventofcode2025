use std::fs;

fn move_dial(instruction: &str, current_position: i32) -> (i32, i32) {
    let mut turns: i32 = 0;

    let direction = instruction.chars().next().unwrap();
    let steps: i32 = instruction[1..].parse().expect("Not a number");
    let multiplier = match direction {
        'L' => -1,
        'R' => 1,
        _ => panic!("Invalid direction")
    };


    let mut final_position = current_position;

    for _ in 0..steps {
        final_position = final_position + multiplier;
        final_position = final_position.rem_euclid(100);

        if final_position == 0 {
            turns += 1;
        }
    }

    (final_position, turns)
}

pub fn main() {
    let text = fs::read_to_string("src/inputs/01.txt").expect("This should be the challenge input");

    let mut current_position: i32 = 50;
    let mut final_turns: i32 = 0;

    for instruction in text.lines() {
        let (new_position, turns) = move_dial(instruction, current_position);
        current_position = new_position;
        final_turns += turns;
    }

    println!("The amount of zeros was: {final_turns}");
}
