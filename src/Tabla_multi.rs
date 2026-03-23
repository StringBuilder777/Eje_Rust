fn main() {
    let mut n = String::new();
    println!("Ingresa un numero: ");
    std::io::stdin().read_line(&mut n).unwrap();
    let n: u64 = n.trim().parse().unwrap();
    let mut resul = String::new();
    for i in 1..=10 {
        println!("{:?} * {:?} = {:?}\n",i, n, (i * n));
        let string_ = format!("{:?} * {:?} = {:?}\n",i, n, (i * n));
        resul.push_str(&string_);
    }
    println!("{:?}",resul.trim().to_string());

}