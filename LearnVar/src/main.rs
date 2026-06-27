
const GLOBAL_CHAR: u32 = 25;

fn main() {
   
}

fn question1(){
    let a: i32 = 10;
    let b: u32 = 20;

    //let c: u32 = b + a;
    


}

fn learnTupe(){
    let tup = (100, 'A', false);
    let tup :(i32, f64, u8) = (500, 6.4, 1);
    println!("tup.0: {}", tup.0);

    let (x, y, z) = tup;
    println!("x: {}, y: {}, z: {}", x ,y ,z);

    let arr = [1, 2, 3, 4, 5];
    let b: [i32; 5] = [1, 2, 3, 4, 5];
    let c = [3;5];



}


fn dataType(){
    let num_a  = 45;
    let num_b: u32 = 46;
    let num_c: u8 = 255;
    let num_d: usize = 46;
    // <size> refer to the system address width
    // 64 bit system -> <size> refer to 64 bit
    let num_e = 0xff;
    let num_f: u8 = b'A';
    
    let x = 2.0;
    let x : f32 = 3.0;

    let t = true;
    let f: bool = false;

    let c = 'z';
    let z: char = 'A';
    let chinese_char = '编';
    let emoji_char = '😃';

    println!("{},{},{}", chinese_char, z, emoji_char);


}

fn learnShadow(){
    let x = 5;
    let x = x +1;
    {
        let x = x *2;
        println!("The value of x in the inner scope is {x}")
    }
    println!("The value of x is: {}", x);
}

fn learnLet(){
     const SPECIAL_NUMBER: i32 = 24;
    let x: i32 = 5 ;
    println!("The value of x is: {x}");
    
    let mut x = 6; // 变量是能重复定议 , 就算类型不同 (shadowing)

    // x = 6 ;
    /*
    
     1. Rust default  的 variable 是 不可变 就是无 `mut` , 在初始化后无法 修改
     如要多次修改, 要加 mut -> ex  let mut x : i32 = 5 
     
     2. 无 mut 的 变量不等於 常量  , 有 const , 为何要分开, 原因未明 

     const 特性 

     - 不可用 mut
     - 要提供类型 , 一般 变量可以不提供类型 , 用初始化数字估计类型
     - 可在任意作用域声明
     - 数值必定在 comply 前可知(固定)
     */
} 
