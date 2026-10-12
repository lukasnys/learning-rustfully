# Quiz Log

Legend: ✅ right first time · 🟡 partly right / needed a hint · ❌→✅ wrong, then worked it out

## Revisit next time

- Where data lives: `String` itself (ptr, len, capacity) is on the stack, its bytes on the heap; string literals live in the binary's read-only memory
- Tracing nested control flow: read the whole structure before tracing
- `for`/`while` can't `break` with a value (only `loop` can)

## 2026-10-12 — Sections 0–24

| #   | Section                      | Question                                                                 | Result | Notes                                                                                              |
| --- | ---------------------------- | ------------------------------------------------------------------------ | ------ | -------------------------------------------------------------------------------------------------- |
| 1   | 13 Statements & Expressions  | Why does `fn add_one(x: i32) -> i32 { x + 1; }` not compile?             | ✅     | Knew the block evaluates to `()`                                                                   |
| 2   | 4 Shadowing                  | `let mut input = "42"; input = input.len();` vs shadowing                | ✅     | Added: shadowing creates a new variable, neither needs `mut`                                       |
| 3   | 24 String & &str             | Why does `+=` fail on a `mut &str` but reassigning works?                | 🟡     | Right about `mut`; thought `s` points to a `&str` and literals live on the stack. Needed hints to get to "baked into the binary" |
| 4   | 23 Ownership                 | What's on the stack/heap for a `String`, and what happens at scope end?  | 🟡     | Thought the whole `String` is on the heap; guessed capacity with a hint; stack popped vs. heap freed via `drop` |
| 5   | 10 Array                     | Why is `days[7]` a compile error but `days[user_input]` a runtime panic? | ✅     | Follow-up: why panic is better than C's out-of-bounds read (UB, Heartbleed)                        |
| 6   | 6 Integers                   | Why is 255u8 + 10 = 9 in release? Why debug/release differ?              | 🟡     | Math right (mixed up 255 max vs 256 values); needed a hint for the speed trade-off                 |
| 7   | 2 Guessing Game              | Why does `Err(_) => continue` type-check against `u32`?                  | ✅     | Introduced the never type `!`                                                                      |
| 8   | General Tips                 | `"hello".len()`, `"héllo".len()`, `"héllo".chars().count()`              | ✅     | Follow-up on why `s[1]` isn't allowed: 🟡 (said UB, but the reason is byte-vs-char ambiguity)       |
| 9   | 22 Loop labels               | Trace a nested `'outer: loop` + `for` with `break 'outer count * 10`     | ❌→✅  | Missed the outer `loop` on the first attempt (said 6), then traced correctly to 90                 |
| 10  | 19 loop / 21 for             | What happens if you remove the label (`break` with value in a `for`)?    | 🟡     | Thought `for` can return a value; then worked out why only `loop` can                              |

Side questions I asked (already explained, don't quiz on them as new material yet):

- Why `'static` has an apostrophe (lifetime syntax, like loop labels)
- String slicing with byte ranges `&s[1..3]`, panics on non-char boundaries
- How `String` capacity is chosen (`from` = exact, growth doubles, `with_capacity`)
