// simple calculator that adds, subtracts, multiplies and divides numbers

use std::io;

fn main() {
    println!("Welcome to the calculator");
    let mut running: bool = true;

    while running == true {
        running = system()
    }
}

fn system() -> bool {
    println!("Enter equation below");
    let mut equation: String = String::new();
    io::stdin()
        .read_line(&mut equation)
        .expect("Failed to get input");

    let input_clean = equation.trim();

    let words: Vec<&str> = input_clean.split(" ").collect();

    let number1_s: &str = words[0];
    let number2_s: &str = words[2];
    let operation: &str = words[1];

    let number1_f: f32 = number1_s
        .parse::<f32>()
        .expect("number one is not a valid float");

    let number2_f: f32 = number2_s
        .parse::<f32>()
        .expect("number two is not a valid float");

    let mut answer: f32 = 0.0;
    let mut cont: bool = true;

    match operation {
        "+" => answer = add(number1_f, number2_f),
        "-" => answer = sub(number1_f, number2_f),
        "*" => answer = mult(number1_f, number2_f),
        "/" => answer = div(number1_f, number2_f).expect("Can't divide by zero"),
        "q" => cont = false,
        _ => panic!("Not a valid operation"),
    }
    println!("{}", answer);
    cont
}

// addition
pub fn add(a: f32, b: f32) -> f32 {
    a + b
}

// subtraction
pub fn sub(a: f32, b: f32) -> f32 {
    a - b
}

// multiplication
pub fn mult(a: f32, b: f32) -> f32 {
    a * b
}

// division
pub fn div(a: f32, b: f32) -> Result<f32, String> {
    if b == 0.0 {
        Err(String::from("cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}
