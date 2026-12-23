use cube_solver::cube;

fn main() {
    for i in cube::phases::search::find_solution(cube::input::input_cube()) {
        print!("{}", i);
    }
}
