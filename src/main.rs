struct Book {
    title: String,
}

struct Library {
    books: Vec<Book>,
}

impl Library {
    fn add_book(&mut self, book: Book) {
        self.books.push(book);
    }

    fn find_book(&self, title: &str) -> Option<&Book> {
        for book in &self.books {
            if book.title == title {
                return Some(book);
            }
        }
        return None;
    }
    fn change(&mut self, title: &str, new_title: &str) -> Option<()> {
        for book in &mut self.books {
            if book.title == title {
                book.title = new_title.to_string();
                return Some(());
            }
        }
        None
    }

    fn remove_book(&mut self, title: &str) -> Option<Book> {
        if let Some(pos) = self.books.iter().position(|book| book.title == title) {
            Some(self.books.remove(pos))
        } else {
            None
        }
    }
}

fn main() {
    let mut my_library = Library { books: Vec::new() };

    // 1. Create a book
    let b = Book {
        title: String::from("Rust 101"),
    };

    // 2. Add it to the library
    my_library.add_book(b);

    // 3. Search for it
    let result = my_library.find_book("Rust 101");

    // 4. Get the title out of 'result'?
    match result {
        Some(book) => println!("Found: {}", book.title),
        None => println!("Book not found!"),
    }
}
