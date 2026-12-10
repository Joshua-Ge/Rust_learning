use std::io;

#[derive(Clone, Copy)]
enum Op {
    Add,
    Sub,
    Mult,
    Div,
}

enum Command {
    Calculate(Op, f64, f64),
    Quit,
}

fn parse_command(line: &str) -> Result<Command, String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() {
        ["q"] => Ok(Command::Quit),
        ["quit"] => Ok(Command::Quit),
        [a, op, b] => {
            let a_f: f64 = a.parse::<f64>().map_err(|_| format!("unknown value {a}"))?;
            let b_f: f64 = b.parse::<f64>().map_err(|_| format!("unknown value {b}"))?;
            let op: Op = Op::parse(op).ok_or_else(|| format!("unknown operator {op}"))?;
            Ok(Command::Calculate(op, a_f, b_f))
        }
        _ => Err(String::from("Invalid arguments")),
    }
}

impl Op {
    fn parse(string: &str) -> Option<Op> {
        match string {
            "+" => Some(Op::Add),
            "-" => Some(Op::Sub),
            "*" => Some(Op::Mult),
            "/" => Some(Op::Div),
            _ => panic!("Cant assoiate operation"),
        }
    }

    fn evaluate(self, number1: f64, number2: f64) -> Result<f64, String> {
        match self {
            Op::Add => Ok(number1 + number2),
            Op::Sub => Ok(number1 - number2),
            Op::Mult => Ok(number1 * number2),
            Op::Div => div(number1, number2),
        }
    }
}

fn div(num1: f64, num2: f64) -> Result<f64, String> {
    if num2 == 0.0 {
        Err(String::from("Can't divide by zero"))
    } else {
        Ok(num1 / num2)
    }
}

fn main() {
    println!("Welcome to calculator");
    let mut running = true;

    while running == true {
        running = system();
    }

    println!("Exiting")
}

fn system() -> bool {
    let mut equation: String = String::new();

    io::stdin()
        .read_line(&mut equation)
        .expect("Failed to get input");

    let mut ans: f64 = 0.0;
    let cont: bool;

    cont = match parse_command(equation.trim()) {
        Ok(Command::Quit) => false,
        Ok(Command::Calculate(op, a, b)) => {
            match op.evaluate(a, b) {
                Ok(answer) => ans = answer,
                Err(e) => println!("Error: {}", e),
            }
            true
        }
        Err(e) => {
            println!("Error: {}", e);
            true
        }
    };

    if cont == true {
        println!("{}", ans);
    }

    cont
}
