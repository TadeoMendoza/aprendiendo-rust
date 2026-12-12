fn main() {
    let a = String::from("Hola");
    // let b = a;// Aquí, `a` se mueve a `b`, y `a` ya no es válido después de esta línea.
    let b = a.clone(); // Aquí, `a` se clona a `b`, y ambos son válidos después de esta línea.

    println!("El valor de b es: {}", b);
    // println!("El valor de a es: {}", a); // Esto causará un error de compilación porque `a` ha sido movido a `b`.
    println!("El valor de a es: {}", a); // Esto funciona porque `a` todavía es válido después de la clonación.

    //con numeros no funciona asi

    let n1 = 5;
    let n2 = n1; // Aquí, `n1` se copia a `n2`, y ambos son válidos después de esta línea.

    println!("El valor de n1 es: {}", n1);
    println!("El valor de n2 es: {}", n2);

    let texto = String::from("Nuevo texto");
    consumir(texto);
    // println!("El valor de texto es: {}", texto); // Esto causará un error de compilación porque `texto` ha sido movido a la función `consumir`.

    //devolver ownership
    let text2 = String::from("Texto 2");
    let text2 = agregar_signo(text2);
    println!("El valor de text2 es: {text2}");

    let texto = String::from("hola mundo");
    let (texto, n) = largo(texto);
    println!("{texto} tiene {n} letras");

    let texto = String::from("hola mundo");
    let n = largo2(texto.clone());
    println!("{texto} tiene {n} letras");

    let texto = String::from("hola mundo");
    let n = largo_con_prestamo(&texto);
    println!("{texto} tiene {n} letras");

    let mut texto = String::from("hola");
    agregar_signo_con_prestamo(&mut texto);
    println!("{texto}");

    let s = String::from("hola");
    let r1 = &s;
    let r2 = &s;
    println!("{r1} {r2}"); // OK: dos lectores a la vez

    let mut s = String::from("hola");
    let r1 = &s; // lectora
    // let r2 = &mut s; // ERROR: pedimos escribir mientras r1 sigue viva
    println!("{r1}");

    let mut s = String::from("hola");
    let a = &mut s;
    //let b = &mut s; // ERROR dos escritores a la vez
    a.push('!');
    // b.push('?');

    let mut s = String::from("hola");
    let r1 = &s;
    let r2 = &s;
    println!("{r1} {r2}"); // última vez que se usan r1 y r2
    let r3 = &mut s; // OK: r1 y r2 ya no se usan más
    r3.push('!');
    println!("{r3}");

    let mut texto = String::from("hola mundo");
    invertir(&mut texto);
    println!("{texto}");

    let mut v = vec![1, 2, 3];
    multiplicar_elementos(&mut v);
    println!("{:?}", v);

    let frase = String::from("hola mundo");
    let hola = &frase[0..4]; // desde el índice 0 hasta el 4 (sin incluirlo)
    let mundo = &frase[5..]; // desde el 5 hasta el final
    let todo = &frase[..]; // todo el texto
    println!("{hola}|{mundo}|{todo}"); // hola|mundo|hola mundo

    let palabra = primera_palabra("hola mundo");
    println!("{palabra}");

    let frase = String::from("hola mundo");
    let p = primera_palabra(&frase); // &String se adapta a &str automáticamente
    println!("{p}"); // hola
    println!("{}", primera_palabra("sin espacios")); // sin

    let frase = String::from("hola mundo");
    let p = primera_palabra(&frase); // préstamo de lectura
    // frase.clear(); // ERROR: modificar mientras p sigue viva
    println!("{p}");

    let a = [1, 2, 3, 4, 5]; println!("{}", suma(&a)); // 15: todo el array
    println!("{}", suma(&a[1..3])); // 5: solo [2, 3]
    let v = vec![10, 20, 30];
    println!("{}", suma(&v)); 

    let palabra = String::from("La palabra más larga es: supercalifragilisticoespialidoso");
    let mas_larga = palabra_mas_larga(&palabra);
    println!("La palabra más larga es: {mas_larga}");

    let numeros = [3, 1, 4, 1, 5, 9, 2, 6, 5];
    let max =  maximo(&numeros);
    println!("El número máximo es: {max}");
    println!("El número máximo es:  {}", maximo(&numeros[1..3]));

    let a = String::from("Hola");
    let b = String::from("Mundo");
    let primero = true;
    let elegido = elegir(&a, &b, primero);
    println!("El elegido es: {}", elegido); 

    let texto= "este es el titulo. este es el cuerpo";
    let mut partes = texto.split('.');
     let resumen = Resumen {
        titulo: partes.next().unwrap(),
        cuerpo: partes.next().unwrap().trim(),
    };
    println!("{:?}", resumen);

    let (cant_palabras, cant_caracteres, palabra_mas_larga) = analizar_texto("Rust es un lenguaje rápido y seguro");
    println!("Cantidad de palabras {cant_palabras}. Cantidad de letras: {cant_caracteres}. Palabra mas larga: {palabra_mas_larga}");
}

fn analizar_texto(texto: &str) -> (usize, usize, &str){
    let palabra_mas_larga: &str;
    let mut cant_palabras: usize = 0;
    let cant_caracteres: usize;
    
    cant_caracteres = texto.len();
    println!("cantidad de caracteres {}", cant_caracteres);
    for _palabras in texto.split_whitespace(){  
        cant_palabras += 1;
    }
    palabra_mas_larga = self::palabra_mas_larga(texto);
    (cant_palabras, cant_caracteres, palabra_mas_larga)
}


#[derive(Debug)]
struct Resumen <'a>{
    titulo: &'a str,
    cuerpo: &'a str,
}

fn elegir<'a>(a: &'a str, b: &'a str, primero: bool) -> &'a str {
     if primero { a } else { b }
}

fn maximo(v: &[i32]) -> i32 {
    let mut max = v[0];
    for &n in v.iter() {
        if n > max {
            max = n;
        }
    }
    max
}

fn palabra_mas_larga(s: &str) -> &str {
    let mut mas_larga: &str = "";
    for palabra in s.split_whitespace() {
        if palabra.len() > mas_larga.len() {
            mas_larga = palabra;
        }
    }
    mas_larga
}

fn suma(numeros: &[i32]) -> i32 {
 let mut total = 0;
 for n in numeros {
 total += *n; // n es una referencia; *n es el valor al que apunta
 }
 total
}

fn primera_palabra(s: &str) -> &str {
 // char_indices() recorre el texto dando (posición, carácter)
 for (i, c) in s.char_indices() {
    if c == ' ' {
        return &s[..i]; // desde el inicio hasta el primer espacio
    }
 }
 s // si no hay espacios, la palabra es todo el texto
}


fn multiplicar_elementos(v: &mut Vec<i32>) {
    for i in v.iter_mut() {
        *i *= 2;
    }
}
fn invertir(s: &mut String) {
    let mut chars: Vec<char> = s.chars().collect();
    chars.reverse();
    *s = chars.into_iter().collect();
}
// fn crear() -> &String { // ERROR
//  let s = String::from("hola");
//  &s // s se destruye al terminar la función...
// } // ...y la referencia apuntaría a la nada

// fn crear() -> String {
//  let s = String::from("hola");
//  s // se mueve hacia quien llama
// }

fn agregar_signo_con_prestamo(s: &mut String) {
    s.push('!');
}

fn largo_con_prestamo(s: &String) -> usize {
    s.len()
}

fn largo(s: String) -> (String, usize) {
    let longitud: usize = s.len();
    (s, longitud)
}
fn largo2(s: String) -> usize {
    s.len()
}

fn consumir(s: String) {
    println!("Consumido: {}", s);
}

fn agregar_signo(mut s: String) -> String {
    s.push('!');
    s
}
