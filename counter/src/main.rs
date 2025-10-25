fn main() {
    let mut counter = 0;

    //taking user input to increase or decrease the counter
    loop {
        println!("Current counter value: {}", counter);
        println!("Enter 'i' to increase, 'd' to decrease, 'r' to reset, or 'q' to quit:");

        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim() {
            "i" => {
                counter += 1;
            }
            "d" => {
                counter -= 1;
            }
            "r" => {
                counter = 0;
            }
            "q" => break,
            _ => println!("Invalid input, please try again."),
        }
    }

    println!("Final counter value: {}", counter);
}
