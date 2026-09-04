struct AlwaysEqual; // make trail 

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
 }

 struct Color(i32, i32, i32);

 struct Point(i32, i32, i32);

 #[derive(Debug, Clone, Copy)]
 struct Rectangle {
    width: u32,
    height: u32
 }
  
 impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }

    fn max(self, other: Self) -> Self {
       let w = self.width.max(other.width);
       let h: u32 = self.height.max(other.height);
       Self { width: w, height: h} 
    }

    fn set_to_max(&mut self, other: Self) {
        *self = self.max(other);
    }
 }
 
 fn testArea(){

    let rec = Rectangle::square(32);
    let s = String::from("helloworld"); 

    let rect = Rectangle {
        width: 30,
        height: 50,
    };

    let rect2: Rectangle = Rectangle { 
        width: 10 ,
        height: 40,
     };

     let react3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can react1 hold react2? {}", rect.can_hold(&rect2));
    println!("Con react1 can hold reac2? {}", Rectangle::can_hold(&rect, &rect2));
    print!("Can react1 hold react3? {}", rect.can_hold(&react3));
    println!("rect is {:#?}", rect);
    println!("react is {rect:#?}");
    print!("Area: {}", rect.area());

    let _ = rect.max(react3);
    //println!("Area: {}", rect.area());
    //print!("Area: {}", rect3.area());


 }
fn tuple_struct(){
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
}


fn user_handle(){
    let mut user1 = User {
        email: String::from("user@example.com"),
        username: String::from("username"),
        active: true,
        sign_in_count: 1,
    };
    user1.email = String::from("new_email@example.com");
}

fn build_user(email: String, username: String) -> User {
    User {
        email,
        username,
        active: true,
        sign_in_count: 1,
    }
}

fn create_two_users(){
    let mut user1 = User {
        email: String::from("a@a.com"),
        username: String::from("user1"),
        active: true,
        sign_in_count: 1,
    };
    let mut user2 = User {
        email: String::from("b@b.com"),
        ..user1
    };
    /*
    user1 之后将无法再被整体使用。

在 Rust 中，当你使用结构体更新语法（..user1）时，没有显式指定的字段（在这里是 username、active 和 sign_count）会从 user1 转移或复制到 user2。

具体原因如下：

username 发生了所有权转移（Move）： username 的类型是 String，它分配在堆上，并且没有实现 Copy trait。因此，当 ..user1 把 username 赋值给 user2 时，username 的所有权就从 user1 真正转移（Move）给了 user2。

email 没有影响： 虽然 email 也是 String，但因为你在 user2 中显式创建了一个新的 String::from("another@example.com")，所以 user1 的 email 并没有被转移。
    
     */
}


fn main() {
    println!("Hello, world!");
}

