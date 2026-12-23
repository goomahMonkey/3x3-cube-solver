use cube_solver::cube;

fn main() {
    for i in cube::phases::search::find_solution(cube::Cube::random())
        .iter()
        .map(|mv| mv.inverse())
        .rev()
    {
        print!("{} ", i);
    }
    println!();
}
