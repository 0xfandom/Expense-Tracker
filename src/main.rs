use std::io;


fn read_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string() // brand new String — ownership moves to caller
} // input dies but the NEW String safely moves out
  


fn main() {
    println!("Welcome to Expense Tracker!");
    println!("----------------------------");


    loop {
        println!("\nWhat do you want to do?");
        println!("1. Add expense");
        println!("2. View all expenses");
        println!("3. View total");
        println!("4. Quit");

        let choice = read_input();

         match choice.as_str() { // String ──── .as_str() ────► &str (a window into the String)
            "1" => println!("Add expense coming soon..."),
            "2" => println!("View all coming soon..."),
            "3" => println!("View total coming soon..."),
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice, try again."),
        }

    }

}
