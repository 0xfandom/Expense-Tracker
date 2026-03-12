use std::io;


fn read_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string() // brand new String — ownership moves to caller
} // input dies but the NEW String safely moves out
  
fn add_expense(expenses : &mut Vec<String>){
    println!("Enter description:");
    let description = read_input();

    println!("Enter amount:");
    let amount = read_input();

    let expense = format!("{}:{}", description, amount);
    expenses.push(expense);

    println!("Added !");
}

fn view_all(expenses : &Vec<String>){
    if expenses.is_empty(){
        println!("No Expenses yet !");
        return;
    }

    // iter : to iterate on that vector , enumerate wraps and returns tuple with (index,value)
    for (i,item) in expenses.iter().enumerate(){
        println!("{}. {}" , i+1 , item);
    }
}

fn view_total(expenses: &Vec<String>) {
    let mut total: f64 = 0.0;

    for expense in expenses {
        let parts: Vec<&str> = expense.split(':').collect();
        if parts.len() == 2 {
            if let Ok(amount) = parts[1].trim().parse::<f64>() {
                total += amount;
            }
        }
    }

    println!("Total: ${:.2}", total);
}

fn main() {

    let mut expenses: Vec<String> = Vec::new();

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
            "1" => add_expense(&mut expenses),
            "2" => view_all(&expenses),
            "3" => view_total(&expenses),

            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice, try again."),
        }

    }

}
