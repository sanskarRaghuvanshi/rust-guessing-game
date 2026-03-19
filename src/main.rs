use std::io;
use rand::prelude::*;
use rand::thread_rng;


fn main() {
    let guess_list = ["grapes", "oranges", "pears", "apples", "bananas"];
    let mut   rng = thread_rng();

    let index = rng.gen_range(0..guess_list.len());
    let random_fruit = guess_list[index];

    println!(" Guess the fruit!");
loop {
    

    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(_) => {
            let fruit_selected = input.trim().to_lowercase();

            if fruit_selected == random_fruit {
                println!(" Correct! It was {}", random_fruit);
                break;
            } else {
                println!(" Wrong! It was ");
            }
        }
        Err(error) => {
            println!("Error reading input: {}", error);
        }
    }
}
}