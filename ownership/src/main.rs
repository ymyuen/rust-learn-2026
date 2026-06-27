use std::rc::Rc;

fn main() {
    println!("Hello, world!");
   /*  let b = Box::new(0);
    let b2 = b;
    println!("{}", b);
    println!("{}", b2);
    */
    move_owner();
}

// question 1 

fn call_return_a_string() {
    let value = return_a_string();
    println!("{}", value);
}

fn call_return_a_string_in_rc_mode(){
    let value = return_a_string_rc();
    println!("{}", value);
    // reference count = 0 -> remove heap data from String::form("Hello world!")
    
}

fn call_return_a_string_init_mode(){
    let mut s = String::from("hello");
    return_a_string_updateValue(&mut s);
    println!("{}",s)
}

/* Fixing an Unsafe program: returning a reference to the Stack
fn return_a_string()->&String {
    let s = String::from("hello");
    &s
}
*/
fn return_a_string()->String {
    let s = String::from("hello");
    s
}

fn return_a_string_static() -> &'static str {
    "hello, world"
    // &'static str <- keep the return param  life cycle to the end of the program
}

fn return_a_string_rc() -> Rc<String> {
    let s = Rc::new(String::from("Hello, World!"));
    Rc::clone(&s)
    /*
    clone the reference of s and add 1 to the reference count
     */
}

fn return_a_string_updateValue(output: &mut String) {
    output.replace_range(.., "Hello world");
    //.. <- refer to all string
}
///////////////////////////////////////
/// question 2 

fn call_stringify_name_with_title() {
    let mut name = vec! [String::from("Ferris")];
    let first: String = stringify_name_with_title(&mut name);
    println!("{}", first);
}

fn call_stringly_name_with_title_clone() {
    let mut name = vec![String::from("Ferris")];
    let first = &name[0];
    let full = stringify_name_with_title_clone(&name);
    println!("{}", first);
    println!("{:?}", name);
    println!("{}", full);
}



fn stringify_name_with_title(name:  &mut  Vec<String>) -> String{
    name.push(String::from("Esq."));
    let full = name.join("");
    full
}

fn stringify_name_with_title_clone(name: &Vec<String>) -> String {
    let mut name_clone = name.clone();
    name_clone.push(String::from("Esq,"));
    let full = name_clone.join(" ");
    full
}

fn stringify_name_with_title_v2(name: &Vec<String>) -> String{
    let mut full = name.join(" ");
    full.push_str("Esq.");
    full
}/////////////////////
/// Question3

fn add_big_strings(dst: &mut Vec<String>, src: &[String]) {
 //let largest = dst.iter().max_by_key(|s| s.len()).unwrap();
 // find the max len string
 // <- new borrowing &String -> the orginal &mut R W permission will be canelled
 
 let largest = dst.iter().max_by_key(|s| s.len()).unwrap().clone();

 for s in src {
  if s.len() > largest.len(){
      dst.push(s.clone());
      // read 
  }
 }
}

fn add_big_strings_v2(dst: &mut Vec<String>, src: &[String]) {
    let largest = dst.iter().max_by_key(|s|s.len()).unwrap();
    /*
     filer and create new to Vec for the result (cloned().collect())
    */
    let to_acc: Vec<String> = src.iter().filter(|s| s.len() > largest.len()).cloned().collect();
    dst.extend(to_acc);
    /*
    All permission will be recovered, so the dst can be writed. 
     */
}

fn add_big_strings_v3(dst: &mut Vec<String>, src: &[String]) {
    let largest_size = dst.iter().max_by_key(|s| s.len()).unwrap().len();
    for s in src {
        if s.len() > largest_size {
            dst.push(s.clone());
        }
    }
}
////////////////
/// Question 4 

fn heap_onwership_move(){
  //String data is on heap , i32 is on stack -> String can clone directly just assign but i32 can 
  
  let v: Vec<i32> = vec![0,1,2];
  let n_ref: &i32 = &v[0];
  let n = *n_ref;
  
  let v: Vec<&str> = vec!["hello"];
  let s_ref = v[0];
  let s: &str = s_ref ;

  let v: Vec<String> = ["hello world"].into_iter().map(String::from).collect();
  let s =  v[0].clone();
 
}
////////////////
/// question 5 
   fn tupe_handling(){
    /*
    For tuple , we can consider all element have independent permission. 
     */
     let mut name = (
        String::from("Ferris"),
        String::from("Rustacean")
     );
     let first = &name.0;
     name.1.push_str(", Esq.");// second element also have write permission.
     println!("{first} {}", name.1);
   }

   fn tupe_handling_v2(){
     let mut name = (
        String::from("Ferris"),
        String::from("Rustacean")
     );
     let first = get_first(&mut name);
     /*
      Go through the get_first function 
      Rust complier will belive that both name.1 amd name.0 are borrowed with mutable permssion
      */
     //name.1.push_str(", Esq.");
     println!("{}", first); //<- all name -> first (life crycle)
     println!("{}", name.1);

   }




  fn get_first(name: &mut (String, String)) -> &String {
    &name.0 
  }

////////////////////////// 
/// question 6 

fn vec_permission(){
    let mut a = [0,1,3,4,5];
    let x = &mut a[1];
    *x += 1;

    /*let y = &a[2];
    *x += *y;*/
    //The read permission from a will be cancelled because of &mut a[1];
    //so it is impossible to read &a[2] from a;

    println!("{:?}", a);
}

///////////////////


fn move_owner(){
    let first = String::from("Ferris");
    let full = add_suffix(first.clone());
    //add_suffix(name);
    println!("{full}, originally {first}");
}

fn add_suffix(mut name: String) -> String {
    name.push_str("jr.");
    name
}
