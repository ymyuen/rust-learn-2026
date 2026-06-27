use std::default;
/*
你可以將 Rust 嘅核心規則簡化為一句口訣：
「要麼多個同時讀 (Multiple Readers)，要麼一個獨佔寫 (One Writer)，兩者絕對不能共存。」

*/
fn main() {
    println!("Hello, world!"); 
    reference_example();
}

fn first_or(strings: &Vec<String>, default: &String) -> &String {
    if strings.len() > 0 {
        &strings[0]
    }else{
        default
    }
    /*
    1. 编译器的“近视眼”：它只看函数签名，不看函数体
    Rust 编译器在编译调用该函数的外部代码时，绝对不会去读你的函数体里面写了什么（它不关心你是不是 if 返回一个、else 返回另一个）。它只看函数的签名（Signature）：

    Rust
    fn first_or(strings: &Vec<String>, default: &String) -> &String
    这时候对编译器来说，这里有两座完全独立的内存大山：

    内存山 A：strings 占用的内存。

    内存山 B：default 占用的内存。

    当你返回一个 &String 时，编译器抓狂了：“你给我返回了一个指针，但它到底指向山 A 还是山 B？你没告诉我，我猜不到！”

    2. 为什么“猜不到”会导致后续的代码崩溃？（RWO 权限危机）
    正如视频里讲的 RWO 权限模型，Rust 必须要追踪每一块内存的借用状态。如果编译器不知道你返回的指针指向谁，它就无法在接下来的代码中管理权限。

    我们来看一个由于“猜不到”而可能导致的致命隐患：

    Rust
    // 假设编译器允许上面的函数不写生命周期直接通过
    let mut my_strings = vec![String::from("hello")];
    let my_default = String::from("world");

    // 调用函数，拿到返回的指针 res
    let res = first_or(&my_strings, &my_default); 

    // 此时，如果 res 实际上指向的是 my_strings[0]...
    // 但编译器“猜不透”，误以为 res 指向的是 my_default！

    my_strings.clear(); // 灾难发生！编译器以为 my_strings 没人借用，于是允许你清空它！
                        // 这导致 my_strings 堆上的内存被真正释放（RAM released）了！

    println!("{}", res); // 此时 res 变成了悬空指针（Dangling Pointer），直接读取垃圾内存！
    看到了吗？正是因为编译器在编译时必须绝对掌握指针的去向，它才能死死锁住对应变量的写（W）和所有权（O）权限。如果它不知道 res 到底是谁的间谍，它就无法锁住正确的变量，进而导致 RAM 在后续代码中被意外释放！

    3. 怎么解决？告诉编译器他们有“相同的寿命”
    为了解决这个编译错误，你必须使用 Rust 的生命周期参数（Lifetime）。通过加上 'a 标记，你相当于在函数签名上和编译器签了一份契约：

    Rust
    fn first_or<'a>(strings: &'a Vec<String>, default: &'a String) -> &'a String
    这句话的意思是：

    “亲爱的编译器，不用猜了。无论我最终返回的是 strings 还是 default 的指针，这个返回值的寿命（Lifetime）都同时和这两个参数绑定。只要返回值 res 还活着，strings 和 default 的内存就都必须保持被冻结状态，谁也不准动！”

    有了这个契约，编译器就能在后续代码中同时锁住两变量的权限，从而彻底杜绝了悬空指针的可能。
    
     */
}




fn mut_reference(){
    let mut v :Vec<i32> = vec![1,2,3];  // <- R , W, O
    let num: &mut i32 = &mut  v[2]; // num <- R,  _ , O   *num <- R, W , _   v<- _,_,_
    /*
    - The dereference for num will have the write permission and all permission from v will be cancelled.
    - The ownership permission also will be ignored from dereference of num. 
     */
    let num2: &i32 = &*num; // <- *num2  <- R , _ , _ *num <- R, _ , _  
    //*num += 1;
    /*
     The dereference for *num of write permission will be cancelled after the num2 reference. 
     We can't update the *num value because of write permission be removed.
    */
    /*
     If 
       let num2: &mut i32 = &mut *num; //num2 <- R, _, O *num2 <- R, W, _ *num <- _, _ ,_
       Same as the v , all the permission will be cancelled temporary because new reference for v be berrowed.  
    
     */
    print!("{} {}", *num , *num2);
}

fn non_mut_reference(){
    let mut v: Vec<i32> = vec![1,2,3]; //<- R, W, O
    let num: &i32 = &v[2]; // <-  num <- R, _, O  *num <- R ,_,_  v<- R, _ , _
    //v.push(4);
    /*
    In the begining, v have the read , write and onwership permission(release the stack and heap memory).
    For the fist non-mutable reference , the wirte permission will be cancelled to avoid unexcepted condition.
    -> "v.push" will force the system to find another bigger ram to fulfill the required capacity.
    -> the num will point to the released address. -> nil reference
    After the life cycle of num complete , the write permission will back to v.       
     */
    print!("Third element is {}", *num);
   // print!("{}", num2);
    v.push(4);
}


fn mut_reference_from_not_mut_variable(){
    let x = 0;
    let mut x_ref = &x;
    
    let y = 1;
    
    //*x_ref += 1;
    // *x_ref dereference -> x <- is not mutable so *x_ref also not mutable 
    // The mutable feature for x_ref is refer to the change of reference address not the orginal data itself 
    // We can assign it on difference reference (update the reference address)
    x_ref = &y;

    
}

fn reference_and_ownershtp(){
    let x = Box::new(1);
    let y = x;
    // println!("x: {}",x);
    // box ownership transfer to y , x can't be accessed

    // to access the x on differen variable. Those variable only is the reference 
    // The ownership will not be transfer for the reference 
    let r1 = &y;
    let r2 = &y;
    print!("r1:{r1}, r2: {r2}");
}



fn reference_example(){
    let m1 = String::from("Hello");
    let m2 = String::from("world");
    println!("m1: {}", m1);
    println!("m1 address: {:p}", &m1);
    greet(&m1, &m2);
    let s = format!("{} {}", m1, m2);
    
}

fn greet(g1: &String, g2: &String){
    println!("{} {}!", g1, g2);
    let address_in_g1 = g1 as *const String;
    println!("{g1}");
    println!("g1 saved address: {:p}", address_in_g1);
    println!("g1 address: {:p}", &g1) 
}
