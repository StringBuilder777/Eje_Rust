use std::vec;

fn main() {
    let mut vecto_nombres  = vec!["java","python","c++"];
    vecto_nombres.push("Rust");
    print!("{:?}", vecto_nombres.iter())
}