fn main() {
    println!("Hello, world!");
}

fn call_first_word(){
    let mut s = String::from("Hello World");
    let word = first_word(&s);
    s.clear();
}


fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}