const PI: f32 = 3.14;
static mut GLOBAL_VARIABLE: u8 = 1;

fn sum(a: i32, b: i32) -> i32 {
    println!("{} + {} = {}", a, b, a + b);
    a + b
}

fn shade() {
    let a = 123;

    {
        let b = 456;
        println!("Inner scope: b = {}", b);

        let a = 777;
        println!("Inner scope: a = {}", a);
    }

    println!("Outer scope: a = {}", a);
}

fn escope() {
    println!("PI = {}", PI);

    unsafe {
        println!("Global variable = {}", GLOBAL_VARIABLE);
    }

    let variable: i32 = 300;
    println!(
        "Variable = {}, size = {} bytes",
        variable,
        std::mem::size_of_val(&variable)
    );

    let decimal: f32 = 2.5;
    println!(
        "Decimal = {}, size = {} bytes",
        decimal,
        std::mem::size_of_val(&decimal)
    );

    let boolean: bool = true;
    println!(
        "Boolean = {}, size = {} bytes",
        boolean,
        std::mem::size_of_val(&boolean)
    );

    let letter: char = 'A';
    println!(
        "Letter = {}, size = {} bytes",
        letter,
        std::mem::size_of_val(&letter)
    );
}

fn main() {
    escope();
    shade();

    println!("Sum = {}", sum(2, 2));

    conditionals();
    repetitions();
    ownership();

    pattern_matching();
    errors();
}

fn conditionals() {
    let age: u8 = 17;
    let person_in_charge_authorized: bool = true;
    let isAdult = age >= 18;

    if isAdult {
        println!("Adult");
    } else if age > 16 && person_in_charge_authorized {
        println!("Minor with authorization");
    } else {
        println!("Minor");
    }

    let condition = if isAdult { "Adult" } else { "Minor" };
    println!("Condition: {}", condition);

    let language = "Rust";
    let proposity = match language {
        "Rust" => "Safe and fast",
        "PHP" => "Web development",
        "Python" => "Easy to learn",
        _ => "Unknown language",
    };
    println!("Proposity of {} is {}", language, proposity);
}

fn repetitions() {
    let mut counter = 0;

    while counter < 5 {
        if (counter == 3) {
            println!("Counter is 3, skipping this iteration");
            counter += 1;
            continue;
        }

        println!("Counter = {}", counter);
        counter += 1;
    }

    for i in 0..=5 {
        println!("For loop: i = {}", i);
    }

    let mut number = 0;
    loop {
        if number >= 3 {
            break;
        }
        println!("Loop: number = {}", number);
        number += 1;
    }
}

fn ownership() {
    let mut one_string = String::from("Hello");
    theft(&mut one_string);

    println!("{}", one_string);
}

fn theft(string: &mut String) {
    string.push_str(", world!");
    println!("Theft: {}", string);
}

fn pattern_matching() {
    for x in 1..=20 {
        println!(
            "{}: {}",
            x,
            match x {
                1 => "Little",
                2 | 3 => "Medium",
                4..10 => "Big",
                _ if x % 2 == 0 => "Even",
                _ => "Very",
            }
        )
    }
}

fn errors() {
    //panic!("This is a panic!");
    match result() {
        Ok(s) => println!("Result: {}", s),
        Err(e) => println!("Error: {}", e),
    }
}

fn result() -> Result<String, u8> {
    //Ok(String::from("All good!"))
    Err(42)
}
