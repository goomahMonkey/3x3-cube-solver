use cube_solver::cube;

fn main() {
    for i in cube::phases::find_solution(cube::input::input_cube()) {
        print!("{}", i);
    }
}
