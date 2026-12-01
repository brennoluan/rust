fn main() {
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
