use cube_solver::cube;
fn main() {
    let cube = cube::input::input_cube();
    for i in cube::phases::search::find_solution(cube) {
        print!("{} ", i);
    }
    println!();
}
