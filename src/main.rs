use cube_solver::cube;
use std::time;
fn main() {
    let cube = cube::input::input_cube();
    let start = time::Instant::now();
    for i in cube::phases::search::find_solution(cube) {
        print!("{} ", i);
    }
    println!();
    println!("Solution found in {:?}", start.elapsed());
}
