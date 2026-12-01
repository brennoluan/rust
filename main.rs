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

    let mut boolean: bool = true;
    boolean = false;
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
}
