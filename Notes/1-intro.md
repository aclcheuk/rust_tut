# Comprehensive Rust
Personal notes for completing [Comprehensive Rust - Google Tutorial](https://google.github.io/comprehensive-rust/index.html) <br>
* Run [Rust Playground](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024) to experiment

## Introduction
### What is Rust?
Rust is a relatively young programming language, first released in 2015. 
* Statically Compiled
* Supports many architectures (ARM, x86 WebAssembly...Linux, Mac, Windows)
* Used for many types of hardware (phones, desktops, servers, boot loaders...)
### Benefits of Rust
* Compile time memory safety - fail early preventing later issues during runtime
* No undefined runtime behaviour
* Modern Language Features

## Type and Values
### Functions
* Functions are introduced with `fn`
* `main() {}` is the entry point of your program
* Blocks are delimited with `{}`
* Statements end with a semicolon `;` 
* Functions can also be "Macros", identified with a trailing `!` e.g. `println!`. We will discuss these more later but they are essentially shortcuts to automatically add more code (metaprogramming)

### Variables
* Rust provides type safety via static typing
* Variables are assigned using `let` e.g. `let x: i32 = 30;`
* Standard variables are **immutable**; use `mut` to make a variable mutable e.g. `let mut x: i32 = 20;`
    * Later you can change `x` with `x = 10;`
    * N.B. if you do this, you will get a warning that the first assignment was not used

### Values
Some examples of built-in types in Rust:
|                        |              Types             |        Literals        |   |   |
|:----------------------:|:------------------------------:|:----------------------:|---|---|
| Signed integers        | i8, i16, i32, i64, i128, isize | -10, 0, 1_000, 123_i64 |   |   |
| Unsigned integers      | u8, u16, u32, u64, u128, usize | 0, 123, 10_u16         |   |   |
| Floating point numbers | f32, f64                       | 3.14, -10.0e20, 2_f32  |   |   |
| Unicode scalar values  | char                           | 'a', 'α', '∞'          |   |   |
| Booleans               | bool                           | true, false            |   |   |

* All underscores are for legibility only so `1_000` == `1000`
* Signed vs Unsigned refer to whether the number can be negative or not (unsigned means the value can only ever be positive)

### Arithmetic
``` rust
fn interproduct(a: i32, b: i32, c: i32) -> i32 {
    return a * b + b * c + c * a;
}

fn main() {
    println!("result: {}", interproduct(4, 20, 314));
}
```

## Control Flow Basics
* `dbg!(var)` prints and returns the variable `var` for quick and dirty debugging
### Blocks and Scopes
* Blocks in Rust are sequences of expressions and are enclosed in curly braces `{}`
* The final expression in a block determines the value and type of the whole block
* Variable scopes are limited to the block they are found in -> Variables essentially get deallocated outside of their scope

## if Expressions
```rust
fn main() {
    let x = 10;
    if x == 0 {
        println!("zero!");
    } else if x < 100 {
        println!("biggish");
    } else {
        println!("huge");
    }
}
```