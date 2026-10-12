# [Learning RustFully](https://www.youtube.com/playlist?list=PLAscMa3kKhHjBYOTrT20kpYMNQX95KU6i)

## General Tips/Pitfalls

You can use `{:?}` (debug representation) or `{:#?}` (pretty debug representation) to print the contents of a tuple, arrays, slices, and other data structures.

You can use `dbg!()` to print a debug statement.

`String::len()` returns the length in bytes. Use `String::chars().count()` to get the number of characters.
This is because Strings are UTF-8. So a character can take 1-4 bytes.
That also means that you can't index into a string with a single index, because it's unclear whether you mean a byte or a character. Be explicit:

- `s.chars().nth(1)` - the character at index 1
- `s.as_bytes()[1]` - the byte at index 1
- `&s[1..3]` - a slice by **byte** range; panics if it cuts a character in half

## 0 - Hello World

- `cargo new` - create a new Rust project
- `cargo run` - run the project
- `cargo build` - build the project
- `cargo check` - see if the code compiles
- `cargo add x` - add a dependency `x` to the project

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
- `fn add_to(x: &mut u32) -> u32 {}` - a function that takes a mutable reference to a `u32`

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

Handling operations that can fail with the `Result` enum:

- `Ok(value)` - the operation succeeded, `value` is the result
- `Err(error)` - the operation failed, `error` is the error
- `.expect("message")` - returns the value inside `Ok`, or panics with `message`
- `match` on a `Result` to handle the error instead of crashing

```rust
let guess: u32 = match guess.trim().parse() {
  Ok(num) => num,
  Err(_) => continue, // skip invalid input
};
```

This compiles even though `continue` isn't a `u32`: `continue` never produces a value (the "never" type `!`), so it fits any `match` arm.
The same goes for `break`, `return`, and `panic!()`.

## 3 - Variables

Variables are immutable by default, but can be made mutable with `mut`:

- `let number = 10;` - immutable
- `let mut change_me = 10;` - mutable

A constant is a value that has to be assigned at compile time, must be explicitly typed, cannot be changed:

- `const PI: f64 = 3.1415;`

## 4 - Variable Shadowing

Shadowing means declaring a new variable with the same name as an existing one.

```rust
let spaces = "      ";
let spaces = spaces.len();
```

- With `mut`, you can change the **value** of a variable but not its **type**.
- With shadowing, you can even change the **type**.
- Shadowing creates a **new** variable. The old one is hidden, not changed.

## 5 - Data Types

There are scalar data types:

- `let number: i32 = 42;` - integer (i8, u8, i16, u16, i32, u32, i64, u64, i128, u128)
- `let pi: f64 = 3.1415;` - floating point (f32, f64)
- `let is_rust_fun: bool = true;` - boolean (bool)
- `let z: char = 'ℤ';` - character (char)

And there are compound data types:

- `let point: (i32, i32) = (10, 20);` - tuple
- `let people: [&str; 2] = ["Lukas", "Margot"];` - array

## 6 - Integers

| Length                 | Signed  | Unsigned |
| ---------------------- | ------- | -------- |
| 8-bit                  | `i8`    | `u8`     |
| 16-bit                 | `i16`   | `u16`    |
| 32-bit                 | `i32`   | `u32`    |
| 64-bit                 | `i64`   | `u64`    |
| 128-bit                | `i128`  | `u128`   |
| Architecture-dependent | `isize` | `usize`  |

- `isize` and `usize` depend on the architecture of your computer (32-bit or 64-bit).
- `i16::MIN` - get the minimum value of `i16`
- `u32::MAX` - get the maximum value of `u32`
- if you don't specify a type, Rust defaults to `i32`

```rust
let mut n: u8 = 255;
n += 10;
println!("{}", n); // panics in debug mode, overflows in release mode (9)
```

`u8` has 256 values (0-255), so 255 + 10 = 265 % 256 = 9.
Debug mode checks every operation to catch bugs early. Release mode skips the checks for speed. Wrapping is still defined behavior (unlike in C).

When overflow is possible, choose the behavior explicitly:

- `n.checked_add(10)` - returns `None` on overflow
- `n.wrapping_add(10)` - always wraps (9)
- `n.saturating_add(10)` - stops at the max (255)

## 7 - Float

| Length | Type  |
| ------ | ----- |
| 32-bit | `f32` |
| 64-bit | `f64` |

- if you don't specify a type, Rust defaults to `f64`

## 8 - Boolean and char

- `let is_rust_fun: bool = true;` - boolean (true, false)
- `let z: char = 'ℤ';` - character (use single quotes)

## 9 - Tuple

A fixed-length group of values with a variety of types into one compound type. Data can either be destructured, or accessed by index.

```rust

let point = (1.5, 3, -2);
let (x, y, z) = point; // access by destructuring
let x = point.0; // access by index

let data = (10, 3.5, false); // variety of types (i32, f64, bool)
```

An empty tuple `()` is also called "unit".

## 10 - Array

A fixed-size sequence of N elements of the same type. Arrays are allocated on the stack.

```rust
let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]; // [&str; 7]

let day_count = [0; 7]; // An array of 7 zeros

let first = days[0];
let last = days[6];

let beyond_last = days[7]; // does not compile
let day_user_input = days[user_input]; // can panic at runtime
```

`days[7]` is caught at compile time because both the index and the length (`[&str, 7]`) are known.
Rust panics an out-of-bounds index at runtime instead of reading random memory like C does (undefined behavior, e.g. the Heartbleed bug).

## 11 & 12 - Functions

```rust
fn repeat(text: &str, times: usize) -> String {
    return text.repeat(times); // Can also be `text.repeat(times)` without `return` and semicolon
}
```

## 13 - Statements and Expressions

A statement is an instruction that performs an action but does not return a value.

```rust
let x = 5; // statement
let y = 10; // statement
println!("x is {}, y is {}", x, y); // statement
```

An expression evaluates to a value.

```rust
5 + 2 // expression
"Lukas".repeat(5) // expression
{ 5 } // expression
```

Adding a `;` to the end of an expression makes it a statement, as the value is discarded.

```rust
5 + 2 // expression, value 7
5 + 2; // statement, value is discarded
```

A block `{ ... }` evaluates to its last expression, as long as that line has no `;`. That's why a function returns its last line without `return`, and why `if` can be used as a value.

## 14 - Comments

```rust
// This is a single-line comment
/* This is a multi-line comment */
/// This is a doc comment
```

## 15 & 16 & 17 - Control Flow

The condition of an `if` check must be a `bool`. Rust has no concept of truthiness.

```rust
let age = 21;

if age < 16 {
    println!("You are not allowed to drive.");
} else if age < 18 {
    println!("You can start learning to drive.")
} else {
    println!("You are allowed to drive.");
}
```

You can also assign a value based on a condition using the `if` expression. Note that all branches must return the same type.

```rust
let num = 11;

let result = if num % 2 == 0 { "even" } else { "odd" };
```

## 18 - Rust without internet

- `rustup doc` - opens the Rust documentation locally in your browser.
- `rustup component add x` - installs component x from the Rust toolchain.

## 19 - `loop`

```rust
let mut counter = 0;
loop {
    counter += 1;

    if counter == 5 {
        break; // breaks out of the loop
    }
}
```

You can also return a value from a `loop`.

```rust
let result = loop {
    break 42;
};
```

## 20 - While loop

```rust
let mut n = 10;

while n > 0 {
    n -= 1;

    if n % 2 == 1 {
        continue; // skip to the next iteration
    }

    println!("n={}", n);
}
```

## 21 - For loop

You can use a `for` loop to iterate over a collection (e.g. an array).

```rust
let numbers: [i32; 5] = [1, 2, 3, 4, 5];
for number in numbers {
    println!("{number} squared is {}", number.pow(2));
}
```

You can also use a `for` loop to iterate over a range of values.

```rust
for number in 1..=5 {
    println!("{number}");
}
```

## 22 - Loop labels

You can use loop labels to break out of a nested loop.

```rust
let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];

'rows: for row in grid {
    for cell in row {
        if cell == 5 {
            println!("Found 5!");
            break 'rows; // stops both loops
        }
    }
}
```

A label and a value can be combined: `break 'outer count * 10;`
The `'` marks a name that isn't a variable or a type (labels, and later lifetimes like `'static`).

## 23 - Ownership

Ways languages manage memory:

- Garbage collection - the runtime looks for memory that is no longer used and frees it (e.g. Java, Go, JavaScript)
- Manual - the developer allocates and frees memory (e.g. C, C++)
- Ownership - Rust's approach: the compiler checks a set of rules. If a rule is broken, the program doesn't compile. There's no runtime cost.

The stack and heap are both parts of memory available to your code:

|              | Stack                                   | Heap                                                                   |
| ------------ | --------------------------------------- | ---------------------------------------------------------------------- |
| Order        | Last in, first out                      | No order                                                               |
| Size of data | Must be known and fixed at compile time | Can be unknown or change at runtime                                    |
| Adding data  | Pushing onto the stack (fast)           | Allocating: the allocator finds free space, returns a pointer (slower) |
| Reading data | Fast                                    | Slower, you have to follow a pointer                                   |

A pointer has a known, fixed size, so it can be stored on the stack while the data it points to lives on the heap.

Ownership takes care of:

- tracking which code is using which data on the heap
- minimizing duplicate data on the heap
- cleaning up unused data on the heap

Some rules for ownership:

1. Each value in Rust has an owner
2. There can only be one owner at a time
3. When the owner goes out of scope, the value is dropped

A variable is valid from where it's declared until the end of its scope (the `{ }` block it's in).

```rust
fn main() {
    {
        let s = String::from("Hello, world!");
        println!("{s}",);
    } // s goes out of scope here: it's dropped and its heap memory is freed

    // println!("{s}"); // compile error: s no longer exists
}
```

## 24 - String and &str

| Type     | Owns its data? | On the stack         | Text lives in               | Can grow? |
| -------- | -------------- | -------------------- | --------------------------- | --------- |
| `&str`   | No (borrowed)  | ptr + len            | Wherever the owner keeps it | No        |
| `String` | Yes (owned)    | ptr + len + capacity | Heap                        | Yes       |

`&str` is a string slice: a view into string data owned by something else (e.g. a string literal or a `String`). String literals are `&str`.

```rust
let mut s = "Hello, world!"; // `&str`
s += "!!"; // compiler error: can't change the text
s = "Something else"; // works: `mut` lets `s` point to different text
```

`String` is a heap-allocated string that owns its data and can be changed.

```rust
let mut s = String::from("Hello, world!"); // `String`
s += "!!"; // works
```

`capacity` is how much heap space is reserved. When `+=` needs more, Rust allocates a bigger chunk, copies the bytes over, and frees the old one.

Converting:

- `String::from("hi")` or `"hi".to_string()` - `&str` to `String`
- `&s` - `String` to `&str` (borrows the `String`)

## 25 - Moves

Where data lives, and when it's freed:

| Data                            | Lives in                      | Freed                                                         |
| ------------------------------- | ----------------------------- | ------------------------------------------------------------- |
| String literal (`"Bob"`)        | Executable (read-only memory) | Never, it exists for the whole program (`&'static str`)       |
| `String` (ptr + len + capacity) | Stack                         | Popped automatically at the end of the scope                  |
| `String` contents               | Heap                          | The compiler inserts a call to `drop` at the end of the scope |

A `String` requests its heap memory from the allocator at runtime (`String::from("Bob")`), and gives it back when its owner goes out of scope.

Assigning a `String` to another variable **moves ownership** of the data.
The data itself doesn't move: it stays in the same place on the heap.

```rust
let original_text = String::from("Bob");
let name = original_text; // ownership moves from `original_text` to `name`

dbg!(original_text); // compile error: use of moved value
dbg!(name); // works
```

- `name` gets a copy of the stack part (ptr + len + capacity). Both now point to the same heap data.
- `original_text` is invalidated, so there's still only one owner. Otherwise both would free the same heap memory at the end of the scope (double free).

## 26 - Clone and Copy

`.clone()` makes a **deep copy**: it allocates new heap memory and copies the data into it.

```rust
let name = String::from("Bob");
let name_copy = name.clone(); // new haep allocation wiht its own copy of "Bob"

dbg!(name); // works: `name` still owns its data
dbg!(name_copy); // works: `name_copy` owns a separate copy
```

- Both variables are valid, and each owns its own heap data.
- Can be expensive, depending on how much data is copied. You call it explicitly, so the cost is visible in the code.

Types whose data lives entirely on the stack (e.g. integers) are cheap to copy, so Rust copies them instead of moving them.
These types implement the `Copy` trait:

```rust
let x = 5;
let y = x; // `x` is copied, not moved

dbg!(x, y); // works
```

Types that implement `Copy`:
- all integer types (`i32`, `u32`, `i16`, ...)
- all floating point types (`f32`, `f64`)
- `bool`
- `char`
- tuples, if all their element types implement `Copy`: `(i32, bool)` does, `(i32, String)` doesn't

## 27 - Ownership and functions

Passing a value to a function works the same as assignment: ownership moves into the parameter, unless the type implements `Copy`.

```rust
fn display_number(n: i32) {
    println!("The number is: {n}");
}

fn greet(name: String) {
    println!("Hello, {name}!");
}

fn main() {
    let n = 200;
    display_number(n); // `n` is copied, because `i32` implements `Copy`
    dbg!(n); // works
    
    let name = String::from("Lukas");
    greet(name); // ownership moves into the parameter `name`
    dbg!(name); // compiler error: use of moved value
}
```

Returning a value moves ownership to the caller. To get ownership back, return the value, e.g. in a tuple together with the result:

```rust
fn total_characters(text: String) -> (String, usize) {
    let length = text.chars().count();
    (text, lengh) // ownership of `text` moves back to the caller
}

fn main() {
    let name = String::from("Lukas");
    let (name, length) = total_characters(name); // shadows `name` with the returned `String`
    
    dbg!(name); // works: the new `name` owns the `String`
    dbg!(length); // 5
}
```
