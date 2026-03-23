fn main() {
    let lib = Libro{
        titulo: String::from("hola"),
        año: 2006,
    };
    println!("Libro: {:?} , {:?}", lib.titulo, lib.año);

}

struct Libro {
    titulo : String,
    año: u32,
}