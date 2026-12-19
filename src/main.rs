
use std::io;

fn main() {
    println!("====================");
    println!("   Rust Calculator");
    println!("====================");

    println!("1. Addition");
    println!("2. Subtraction");
    println!("3. Multiplication");
    println!("4. Division");

    println!("\nChoose an operation:");

    let mut operation = String::new();
    io::stdin()
        .read_line(&mut operation)
        .expect("Failed to read input");

    println!("Enter first number:");

    let mut num1 = String::new();
    io::stdin()
        .read_line(&mut num1)
        .expect("Failed to read input");

    println!("Enter second number:");

    let mut num2 = String::new();
    io::stdin()
        .read_line(&mut num2)
        .expect("Failed to read input");

    let num1: f64 = num1.trim().parse().expect("Please enter a valid number");
    let num2: f64 = num2.trim().parse().expect("Please enter a valid number");

    let result = match operation.trim() {
        "1" => num1 + num2,
        "2" => num1 - num2,
        "3" => num1 * num2,
        "4" => {
            if num2 == 0.0 {
                println!("Error: Cannot divide by zero!");
                return;
            }
            num1 / num2
        }
        _ => {
            println!("Invalid operation!");
            return;
        }
    };

    println!("\n====================");
    println!("Result: {}", result);
    println!("====================");
}
