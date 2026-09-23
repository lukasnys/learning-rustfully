const PI: f64 = 3.1415;

fn main() {
    let number = 10;
    println!("The number is {number}");

    let mut mutable_number = 10;
    mutable_number += 1;
    println!("The mutable number is {mutable_number}");

    const ONE_MINUTE: i32 = 60;
    const ONE_HOUR: i32 = ONE_MINUTE * 60;

    println!("One minute is {ONE_MINUTE}s");
    println!("One hour is {ONE_HOUR}s");

    println!("pi is {PI}");
}
