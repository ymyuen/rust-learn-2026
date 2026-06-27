## Rust 中的 `Result` 及其使用方式（中文说明）

在 Rust 中，**错误处理**首选 `Result<T, E>` 类型。它是一个 **枚举**（enum），能够在 **成功** 与 **失败** 两种状态之间切换，帮助我们在编译期捕获并显式处理错误。

--- 

### 1️⃣ `Result` 的基本定义

```rust
enum Result<T, E> {
    Ok(T),   // 表示成功并携带一个值 T
    Err(E), // 表示失败并携带一个错误值 E
}
```

- **`T`**：成功时返回的数据类型。  
- **`E`**：错误时返回的错误类型，通常实现了 `std::error::Error`。

---

### 2️⃣ 常见的 `Result` 使用场景

| 场景 | 说明 | 示例代码 |
|------|------|----------|
| **文件 I/O** | 打开、读取、写入文件都会返回 `Result` | `std::fs::read_to_string("path.txt")` |
| **网络请求** | `reqwest::get`、`hyper` 等库的调用 | `reqwest::blocking::get(url)` |
| **解析** | `str::parse::<T>()`、`serde_json::from_str` | `"123".parse::<i32>()` |
| **自定义函数** | 任何可能失败的业务逻辑 | `fn compute(x: i32) -> Result<i32, MyError>` |

---

### 3️⃣ 基本操作：`match` 与模式匹配

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_file(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?; // 使用 ? 简化错误传播（后文解释）
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn main() {
    match read_file("hello.txt") {
        Ok(text) => println!("文件内容: {}", text),
        Err(e) => eprintln!("读取文件出错: {}", e),
    }
}
```

- **`match`**：最直观的错误处理方式，必须穷尽所有分支（`Ok` 与 `Err`）。
- **`if let`**：当我们只关心成功情况时可以简化：

  ```rust
  if let Ok(text) = read_file("hello.txt") {
      println!("成功: {}", text);
  }
  ```

---

### 4️⃣ `?` 运算符：错误传播的甜蜜点

- **作用**：如果表达式返回 `Ok(v)`，则取出 `v`；如果返回 `Err(e)`，则立即把 `e` 抛出（返回交给调用者）。
- **前提**：函数的返回类型必须是 `Result<_, E>`，且 `E` 能够从错误类型 **自动转换**（`From` trait）。

```rust
fn demo() -> Result<(), std::io::Error> {
    let mut f = File::open("data.txt")?;   // 若打开失败，直接返回 Err
    let mut buf = String::new();
    f.read_to_string(&mut buf)?;           // 同上
    println!("{}", buf);
    Ok(())
}
```

`?` 让错误处理几乎像 **异常抛出** 那样简洁，但仍然保持 **零成本抽象**（在编译时展开为匹配）。

---

### 5️⃣ 常用的 `Result` 方法（链式调用）(Discuss in future)

| 方法 | 作用 | 示例 |
|------|------|------|
| `map` | 对 `Ok` 中的值进行映射，保持错误不变 | `res.map(|v| v * 2)` |
| `and_then`（aka `flat_map`） | 对 `Ok` 中的值返回另一个 `Result`，实现链式调用 | `res.and_then(parse)` |
| `unwrap_or` | 若为 `Err`，返回提供的默认值 | `res.unwrap_or(0)` |
| `unwrap_or_else` | 若为 `Err`，执行闭包生成默认值 | `res.unwrap_or_else(|e| e.default())` |
| `expect` / `unwrap` | 在 `Ok` 时返回值，`Err` 时 panic（仅用于调试） | `res.expect("必须成功")` |
| `transpose` | 把 `Option<Result<T, E>>` ↔ `Result<Option<T>, E>` | `opt_res.transpose()` |
| `map_err` | 对 `Err` 中的错误进行转换 | `res.map_err(|e| MyError::from(e))` |

> **提示**：在实际项目中，尽量使用 `?`、`map`、`and_then` 等组合式方法，避免显式 `match` 带来的冗余代码。

---

### 6️⃣ 自定义错误类型 (Discuss in future)

```rust
use std::fmt;

#[derive(Debug)]
enum MyError {
    Io(std::io::Error),
    ParseInt(std::num::ParseIntError),
    InvalidData(&'static str),
}

// 为 MyError 实现 std::error::Error（可选，但便于与其他库协作）
impl std::error::Error for MyError {}

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MyError::Io(e) => write!(f, "IO 错误: {}", e),
            MyError::ParseInt(e) => write!(f, "解析整数错误: {}", e),
            MyError::InvalidData(msg) => write!(f, "无效数据: {}", msg),
        }
    }
}

// 让标准错误自动转换为 MyError
impl From<std::io::Error> for MyError {
    fn from(e: std::io::Error) -> Self { MyError::Io(e) }
}
impl From<std::num::ParseIntError> for MyError {
    fn from(e: std::num::ParseIntError) -> Self { MyError::ParseInt(e) }
}
```

使用示例：

```rust
fn read_number(path: &str) -> Result<i32, MyError> {
    let content = std::fs::read_to_string(path)?; // 自动转为 MyError::Io
    let num: i32 = content.trim().parse()?;       // 自动转为 MyError::ParseInt
    if num < 0 {
        return Err(MyError::InvalidData("必须为正数"));
    }
    Ok(num)
}
```

---

### 7️⃣ 完整示例：读取文件、解析为整数、处理错误

```rust
use std::fs;
use std::num::ParseIntError;

fn read_int_from_file(path: &str) -> Result<i32, String> {
    // 读取文件内容
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;

    // 解析为整数
    let num: i32 = content.trim().parse().map_err(|e: ParseIntError| e.to_string())?;

    // 业务校验（示例：必须大于 0）
    if num <= 0 {
        Err(format!("数值必须大于 0，实际为 {}", num))
    } else {
        Ok(num)
    }
}

fn main() {
    match read_int_from_file("data.txt") {
        Ok(v) => println!("读取到的整数是 {}", v),
        Err(err) => eprintln!("错误: {}", err),
    }
}
```

- 这里使用了 `map_err` 把底层错误转换为 `String`，让函数只返回一种错误类型，调用者处理更统一。

---

## 8️⃣ 小结

| 要点 | 关键概念 |
|------|----------|
| **`Result<T, E>`** | 成功 `Ok(T)` / 失败 `Err(E)` |
| **`match` / `if let`** | 手动处理两种分支 |
| **`?` 运算符** | 自动向上传播错误，简化代码 |
| **链式方法** | `map`、`and_then`、`map_err` 等让错误处理像 **函数式** 那样流畅 |
| **自定义错误** | `enum` + `From` 转换 + `Display`/`Error` 实现 |
| **最佳实践** | - 把错误信息向上层统一（自定义错误）<br>- 只在不可恢复的情况下使用 `unwrap/expect`<br>- 通过 `?` 与组合子保持代码简洁 |

> **记住**：Rust 的 `Result` 体系通过显式的 **成功/错误** 两分支，让错误处理在编译期就能检查到，极大提升了程序的安全性和可维护性。希望以上内容能帮助你在实际 Rust 项目中熟练使用 `Result`！如果还有其他疑问，随时提问。