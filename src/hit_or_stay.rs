use crate::dealer::dealer::deal;

use std::io;

pub fn hit_or_stay() -> i32{
    let mut total = deal() + deal();
    println!("Have: {}", total);


    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input)
            .expect("Failed to read line");

        if input == "exit" {
            break;
        }
        if total > 21 {
            return total;
        }

        match input.trim() {
            "hit" => {
                total += deal();
                println!("Have {}", total);
            }
            "stay" => {
                println!("Stayed at {}", total);
                break;
            }
            "exit" => {
                break;
            }
            _ => {
                println!("Invalid input, try again.");
            }
        }
        if total > 21 {
            return total;
        }
    }
    total
}