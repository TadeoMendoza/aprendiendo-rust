use std::io;
fn main() {
    println!("Ingrese nombre: ");
    let mut nombre: String = String::new();
    io::stdin()
        .read_line(&mut nombre)
        .expect("Error al leer el nombre");
    println!("Hola, {}!", nombre.trim());

    println!("Escribí un número:");
    let mut entrada = String::new();
    io::stdin()
        .read_line(&mut entrada)
        .expect("Error de lectura");
    let numero: i32 = match entrada.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Eso no es un número válido");
            return;
        }
    };
    println!("El doble es {}", numero * 2);
    nombre_y_edad();
    operaciones(10, 5, '+');
}

fn nombre_y_edad() {
    println!("Ingrese nombre: ");
    let mut nombre: String = String::new();
    io::stdin()
        .read_line(&mut nombre)
        .expect("Error al leer el nombre");
    println!("Escribí tu edad:");
    let mut entrada = String::new();
    io::stdin()
        .read_line(&mut entrada)
        .expect("Error de lectura");
    let numero: i32 = match entrada.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Eso no es un número válido");
            return;
        }
    };

    println!(
        "Hola, {}! el año que viene vas a tener  {} años.",
        nombre.trim(),
        numero + 1
    );
}

fn operaciones(n1: i32, n2: i32, operador: char) {
    match operador {
        '+' => println!("{} + {} = {}", n1, n2, n1 + n2),
        '-' => println!("{} - {} = {}", n1, n2, n1 - n2),
        '*' => println!("{} * {} = {}", n1, n2, n1 * n2),
        '/' => {
            if n2 == 0 {
                println!("No se puede dividir por cero");
            } else {
                println!("{} / {} = {}", n1, n2, n1 / n2);
            }
        }
        _ => println!("Operador no válido"),
    }
}
