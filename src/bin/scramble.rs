use cube_solver::cube;

fn main() {
    let cube = cube::Cube::random();
    for i in cube::phases::search::find_solution(cube.clone())
        .iter()
        .map(|mv| mv.inverse())
        .rev()
    {
        print!("{} ", i);
    }
    println!();
    println!("{}", cube);
}
