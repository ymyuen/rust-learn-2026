fn main() {
    println!("Hello, world!");
}

fn call_first_word(){
    let mut s = String::from("Hello World");
    let word = first_word(&s);
    s.clear();
}


fn call_first_word_string(){
    let mut s = String::from("Hello world");
    let word = first_word_string(&s); //immutable borrow happen , s -> no onwership permission
    //s.clear();
    println!("The first word is: {}", word);
}

fn call_first_word_str(){
    let mut s = String::from("hello world");
    let mut lit = "Hello rust";
    let word = first_word_string(&s); 
    //let word_2 = first_word_string(&lit);
    let word_3 = first_word_str(&s);
    let word_4 = first_word_str(&lit);
    /*
    &String not accept &str
    &Str accept both &String and &Str 
     */
}

fn i32_slice(){
    let a  = [1,2,3,4,5];
    let slice = &a[1..3];
    assert_eq!(slice, &[2,3]);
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

fn first_word_string(s: &String) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    &s[..]
    
}

fn first_word_str(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    &s[..]
    
}


fn slice_init (){
    let s = String::from("hello world");
    //should be UTF-8 string  -> start and end index should be valid UTF-8 border -> otherwise, get error.
    let slice = &s[0..2];
    let slice = &s[..2];

    let len = s.len();
    let slice = &s[3..len];
    let slice = &s[3..];

    let slice = &s[0 .. len];
    let slice = &s[..];

}