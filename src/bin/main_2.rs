use my_project::first::math;
use my_project::first::strings;
use my_project::second::ls;

fn main() {
    println!("2 + 3 = {}", math::add(2, 3));
    strings::hello();
    println!("main_2");

    let res  = ls::ls();
    println!("Exit: {:?}", res.status.code());
    println!("Stdout:\n{}", res.stdout);
    println!("Stderr:\n{}", res.stderr);
}