use std::io;

fn main() {
    println!("Hello get number for NxN");
    let mut in_ = String::new();
    io::stdin().read_line(&mut in_).expect("No se inserto");
    let num :usize = in_.trim().parse().expect("No es un nuemro");
    let mut array_ = vec![vec![1;num];num];

    for i in 0..num{
        for j in 0..num{
            array_[i][j] = ((i+1) * (j+1)) as i32;
        }
    }

    print!("array: {:?}",array_)
}