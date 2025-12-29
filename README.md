# Rust Library Manager

A lightweight, memory-safe library management system built to explore Rust's core principles of ownership, borrowing, and memory management.

## Overview

This project serves as a deep dive into Rust's unique approach to memory safety. Unlike traditional Object-Oriented systems, this library manager uses a strict ownership model to ensure that data remains consistent and free of null-pointer exceptions or data races.

## Features

* **Ownership-Based Storage:** Uses `Vec<Book>` where the `Library` struct maintains full ownership of its collection.
* **Safe Lookups:** Implements searching via `Option<&Book>` to handle missing entries without crashes.
* **Mutable State Management:** Utilizes `&mut self` and `&mut Book` for controlled, safe updates to book metadata.
* **Safe Deletion:** Implements item removal that handles memory shifting within the heap-allocated vector while returning ownership to the caller.
* **Pattern Matching:** Uses `match` and `if let` blocks for idiomatic error and result handling.

## Core Concepts Explored

### 1. The Borrow Checker
The system ensures that you cannot modify a book while another part of the program is viewing it. This prevents "use-after-free" bugs and ensures thread-safe data access.

### 2. Move Semantics
When a `Book` is created and added to the `Library`, ownership is transferred into the library's vector. This ensures there is only ever one "source of truth" for a book's data, eliminating double-free errors.

### 3. Option Pattern
By returning `Option<T>` instead of null pointers, the API forces the caller to handle the "Not Found" case at compile time, making the application inherently more stable.

## Usage

```rust
fn main() {
    let mut my_lib = Library { books: Vec::new() };

    // Adding a book (Ownership moves here)
    my_lib.add_book(Book { 
        title: String::from("Rust 101") 
    });

    // Safe searching via Pattern Matching
    match my_lib.find_book("Rust 101") {
        Some(book) => println!("Found: {}", book.title),
        None => println!("Book not found."),
    }

    // Safe modification via internal mutation
    my_lib.change("Rust 101", "Rust 202");
    
    // Ownership transfer back to caller on removal
    let removed_book = my_lib.remove_book("Rust 202");
}