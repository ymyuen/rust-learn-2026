use std::result;

fn main() {
    println!("Hello, world!");
}


fn for_range(){
    for number in (1..4).rev() {
        println!("{number}!")
    }
    println!("LIFTOFF");
}

fn for_usage(){
    let a = [10,20,30,40,50];
    for element in a {
        print!("The value is: {element}")
    }
}

fn loop_break(){
    let mut count = 0;
    'counting_up: loop {
         print!("count = {count}");
         let mut remaining = 10;
         loop {
            print!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -=1;
         }
         count += 1;
    }
    print!("count = ${count}")
}

fn loop_call(){
    let mut counter = 0;
    let result = loop {
        counter  += 1 ;
        if counter == 10 {
            break  counter * 2;
        } 
    };

    print!("The result is {result}")
}

fn if_expression (){
    let condition = true;
    let number = if condition {5} else { 6 };
    println!("The value of number is : {number}");
}

fn if_call(){
    let number = 6;
    
    if number % 4 == 0 {
        println!("number is divisible by 4");
    }else if number % 3 == 0 {
        println!("number is divisible by 3");
    }else if number % 2 == 0 {
        println!("number is divisible by 2");
    }else {
        println!("number is not divisible by 4, 3, or 2");
    }


}