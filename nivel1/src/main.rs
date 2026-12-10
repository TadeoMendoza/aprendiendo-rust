fn main() {
    let celsius = 36.6;
    let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
    println!("{}°C es equivalente a {:.2}°F", celsius, fahrenheit);

    let a: u8 = 200;
    let b: u8 = 100;

    println!("{:?}", a.checked_add(b));
    println!("{}", a.saturating_add(b));
    println!("{}", a.wrapping_add(b));
    let ceros = [0; 8];
    println!("{:?}", ceros);

    let tupla = ("Tadeo", 25, true);
    println!("{:?}", tupla);
    println!(
        "Nombre: {}, Edad: {}, Estudiante: {}",
        tupla.0, tupla.1, tupla.2
    );
    let (nombre, edad, gusta_programar) = tupla;
    println!(
        "Nombre: {}, Edad: {}, Estudiante: {}",
        nombre, edad, gusta_programar
    );

    let array: [f64; 5] = [21.5, 19.0, 24.3, 18.2, 22.8];
    println!("{:?}", array);
    let mut temp_maxima = 0.0;
    let mut promedio = 0.0;
    for i in array {
        if i > temp_maxima {
            temp_maxima = i;
        }
        promedio += i;
    }
    promedio /= array.len() as f64;
    println!("Temperatura máxima: {}", temp_maxima);
    println!("Promedio: {}", promedio);
    println!("suma: {}", suma(5, 10));
    suma_sin_return(5, 10);
    println!("cuadrado: {}", cuadrado(5));
    println!("es_par: {}", es_par(6));
    let (max, min) = temperatura_mayor_y_menor(&array);
    println!("Temperatura máxima: {}", max);
    println!("Temperatura mínima: {}", min);
    println!("promedio: {}", self::promedio(5.0, 10.0));
    println!("area_rectangulo: {}", area_rectangulo(5.0, 10.0));
    println!("factorial: {}", factorial(5));

    //repetir hasta frenar manualmente
    let mut n = 0;
    let resultado = loop {
        n += 1;
        if n == 10 {
            break n * 2;
        }
    };
    println!("resultado: {}", resultado);

    //repetir hasta cumplir condicion
    let mut cuenta = 3;
    while cuenta > 0 {
        println!("{cuenta}...");
        cuenta -= 1;
    }
    println!("¡Despegue!");
    // Rango: 0..5 va de 0 a 4
    for i in 0..5 {
        print!("{i} ");
    }
    println!();
    // Rango inclusivo: 1..=5 incluye el 5
    for i in 1..=5 {
        print!("{i} ");
    }
    println!();
    // En reversa
    for i in (1..=3).rev() {
        print!("{i} ");
    }
    println!();
    // Recorrer un array
    let frutas = ["manzana", "pera", "uva"];
    for fruta in frutas {
        println!("Me gusta la {fruta}");
    }
    // Con índice incluido
    for (i, fruta) in frutas.iter().enumerate() {
        println!("{i}: {fruta}");
    }

    'externo: for i in 1..=3 {
        for j in 1..=3 {
            if i * j == 4 {
                break 'externo; // sale de AMBOS bucles
            }
            println!("{i} x {j} = {}", i * j);
        }
    }

    for i in 1..=30 {
        if i % 5 == 0 && i % 3 == 0 {
            println!("fizzbuzz")
        }
        if i % 3 == 0 {
            println!("fizz")
        }
        if i % 5 == 0 {
            println!("buzz")
        }
    }

    let mut a = 0;
    let mut b = 1;
    for i in 0..15 {
        let siguiente = a + b;
        a = b;
        b = siguiente;
    }
    println!("Fibonacci: {}", a);
    let mut n = 0;
    let mayor_que_cien = loop {
        n += 1;
        if n > 100 && n % 7 == 0 {
            break n;
        }
    };
    println!(
        "El primer número mayor que 100 y divisible por 7 es: {}",
        mayor_que_cien
    );
    for i in 1..=50 {
        if es_primo(i) {
            println!("{} es primo", i);
        }
    }
}

fn es_primo(n: i32) -> bool {
    if n <= 1 {
        return false;
    }
    for i in 2..=((n as f64).sqrt() as i32) {
        if n % i == 0 {
            return false;
        }
    }
    true
}
fn suma(a: i32, b: i32) -> i32 {
    a + b
}

fn suma_sin_return(a: i32, b: i32) {
    println!("La suma es: {}", a + b);
}

fn temperatura_mayor_y_menor(temperaturas: &[f64]) -> (f64, f64) {
    let mut temp_maxima = temperaturas[0];
    let mut temp_minima = temperaturas[0];

    for &temp in temperaturas.iter() {
        if temp > temp_maxima {
            temp_maxima = temp;
        }
        if temp < temp_minima {
            temp_minima = temp;
        }
    }

    (temp_maxima, temp_minima)
}
fn cuadrado(n: i32) -> i32 {
    n * n
}
fn es_par(n: i32) -> bool {
    n % 2 == 0
}
fn promedio(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}
fn area_rectangulo(base: f64, altura: f64) -> f64 {
    base * altura
}

fn factorial(n: u64) -> u64 {
    let mut resultado = 1;
    for i in 2..=n {
        println!("i: {}", i);
        resultado *= i;
    }
    resultado
}
