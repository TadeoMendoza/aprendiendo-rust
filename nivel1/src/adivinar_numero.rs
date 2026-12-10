use rand::Rng;
use std::io;
fn main() {
    const MAX_INTENTOS: u8 = 7;
    let numero_secreto = rand::random::<u32>() % 100 + 1;
    let mut intentos = 0;
    println!(
        "Adivina el número secreto entre 1 y 100. Tienes {} intentos.",
        MAX_INTENTOS
    );
    loop {
        if intentos == MAX_INTENTOS {
            println!(
                "Has agotado tus intentos. El número secreto era: {}",
                numero_secreto
            );
            break;
        }
        println!("Ingrese un numero: ");
        let mut entrada = String::new();
        io::stdin()
            .read_line(&mut entrada)
            .expect("Error de lectura");
        let numero: u32 = match entrada.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Eso no es un número válido");
                continue;
            }
        };
        if revisar_numero(numero, numero_secreto) {
            break;
        }
        intentos += 1;
    }
}

fn revisar_numero (numero: u32, numero_secreto: u32) -> bool {
    if numero < numero_secreto {
        println!("El número secreto es mayor que {}.", numero);
        false
    } else if numero > numero_secreto {
        println!("El número secreto es menor que {}.", numero);
        false
    } else {
        println!("¡Felicidades! Has adivinado el número secreto: {}.", numero);
        true
    }
}