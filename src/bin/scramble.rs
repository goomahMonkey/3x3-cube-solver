use cube_solver::cube;
use std::{io, io::Write, time};

fn main() {
    let scrambles: u32;
    print!("Enter number of scrambles: ");
    io::stdout().flush().unwrap();
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        match input.trim().parse::<u32>() {
            Ok(num) => {
                if num == 0 {
                    println!("Please type a positive integer.");
                    continue;
                }
                scrambles = num;
                break;
            }
            Err(_) => println!("Please type a positive integer."),
        }
    }
    let start = time::Instant::now();
    cube::phases::generate_tables();
    println!("Tables generated in {:?}", start.elapsed());
    for _ in 0..scrambles {
        let cube = cube::Cube::random();
        let mut solution = String::new();
        for i in cube::phases::search::find_solution(cube.clone(), 23)
            .unwrap()
            .iter()
            .map(|mv| mv.inverse())
            .rev()
        {
            solution += &format!("{} ", i);
        }
        for (i, line) in format!("{}", cube).lines().enumerate() {
            if solution.chars().count() > 69 {
                panic!()
            }
            if i == 4 {
                print!("{}", solution);
                print!("{}", " ".repeat(69 - solution.chars().count()));
            } else {
                print!("{}", " ".repeat(69));
            }
            println!("{}", line);
        }
        println!();
        io::stdout().flush().unwrap();
    }
}
