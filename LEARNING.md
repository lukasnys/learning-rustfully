# [Learning RustFully](https://www.youtube.com/playlist?list=PLAscMa3kKhHjBYOTrT20kpYMNQX95KU6i)

## 0 - Hello World

- `cargo new` - create a new Rust project
- `cargo run` - run the project
- `cargo build` - build the project

```rust
println!(""); // print to the console
```

## 2 - Guessing Game

Generating random numbers:
- `rand::random_range` for generating random numbers
- `start..end` is a range expression (inclusive of `start`, exclusive of `end`)
- `start..=end` is a range expression (inclusive of `start`, inclusive of `end`)

`mut` keyword:
- `let mut a;` - a mutable variable
- `fn add_to(mut x: u32) -> u32 {}` - a function that takes a mutable `u32`
- `fn add_to(&mut x: u32) -> u32 {}` - a function that takes a mutable reference to a `u32`

Comparing two values using `Ordering` enum:
- `std::cmp::Ordering::Equal`
- `std::cmp::Ordering::Greater`
- `std::cmp::Ordering::Less`

Reading from standard input:
- `std::io::stdin()` - returns a handle to the standard input
- `std::io::stdin().read_line(&mut buffer)` - reads from std into `buffer`

Control flow based on pattern matching:
- `match` - every pattern must be handled exhaustively
- `_` - the default pattern (wildcard)
