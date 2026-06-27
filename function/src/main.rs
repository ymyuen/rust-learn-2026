fn main() { // () <- hidden return type 
    println!("Hello, world!");
    print_labeled_measurement(5, 'h');
    
    ()
}

fn block_expressions(){
    let y = {
        let x = 3;
        x+1
    };
    print!("The value of y is : {y}");
}


fn print_labeled_measurement(value: i32, unit_label: char){
    println!("The measurement is: {value}{unit_label}");
}

fn aother_function(x: i32){
    println!("The value of x is: {x}");
}

fn call_plus_one() {
    let x = plus_one(5);
    
    println!("The value of X is : {x}");
}

fn plus_one(x : i32)-> i32{
    x + 1
}

