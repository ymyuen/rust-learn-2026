use std::io::stdin;
// Prelude
/*
Some common function from "std"  will be preloaded to every rust program.

"std" is the common library for rust program.

"::" 在 Rust 中，:: 是 路徑限定符（path qualifier），用於分隔模組層級，類似於其他語言中的 .，但功能更強大且語義更明確。

總結：:: 在 Rust 中是模組/類型層級的路徑分隔符，用於在編譯時解析靜態結構；而 . 用於運行時訪問值或實例的欄位/方法。這種區分是 Rust 類型系統和安全设计的核心部分。

*/
fn main() {
    let mut msg = String::new();
    println!("Please enter message");
    stdin().read_line(&mut msg).unwrap();
    /*
    unwrap() 是 Rust 標準庫中 Result<T, E> 和 Option<T> 這兩個枚舉類型提供的方法，用於獲取內部值，但可能在錯誤時觸發 panic（崩潰）。

    1. 對 Result<T, E> 的行為

    let result: Result<i32, std::io::Error> = Ok(42);
    let value = result.unwrap();  // value = 42

    let err_result: Result<i32, std::io::Error> = Err(std::io::Error::new(...));
    let value = err_result.unwrap();  // ❌ 觸發 panic！
    2. 對 Option<T> 的行為

    let opt: Option<i32> = Some(42);
    let value = opt.unwrap();  // value = 42

    let none_opt: Option<i32> = None;
    let value = none_opt.unwrap();  // ❌ 觸發 panic！

    分解步驟：
    stdin()

    返回 Stdin 實例（值類型，不是 Result）
    類型：std::io::Stdin
    .read_line(&mut msg)

    方法簽名：fn read_line(&self, buf: &mut String) -> Result<usize, std::io::Error>
    返回 Result<usize, Error>：
    Ok(n)：成功讀取 n 個字節
    Err(e)：讀取失敗（I/O 錯誤）
    .unwrap()

    如果 read_line 返回 Ok(n)，取得 n（值會被丟棄，因為沒有賦值）
    如果返回 Err(e)，程序 立即 panic，顯示錯誤信息並中止執行

    安全替代方案
    方案 1：模式匹配（全面處理）

    match stdin().read_line(&mut msg) {
        Ok(n) => println!("成功讀取 {} 字節", n),
        Err(e) => eprintln!("讀取失敗: {}", e),
    }
    方案 2：if let（只處理成功）

    if let Ok(n) = stdin().read_line(&mut msg) {
        println!("成功讀取 {} 字節", n);
    } else {
        eprintln!("讀取失敗");
    }
    方案 3：? 操作符（傳播錯誤，推薦）

    fn read_input() -> Result<String, std::io::Error> {
        let mut msg = String::new();
        stdin().read_line(&mut msg)?;  // 錯誤時自動返回 Err
        Ok(msg)
    }

    // 使用時：
    let input = read_input().expect("讀取輸入失敗");
    這是最常見的 Rust 錯誤處理模式，將錯誤傳遞給調用者處理。

    方案 4：expect()（自定義 panic 信息）

    stdin().read_line(&mut msg).expect("讀取標準輸入失敗");
    比 unwrap() 好一點，panic 時會顯示自定義信息，更容易調試。

    完整安全示例

    use std::io::{self, Write};

    fn main() -> io::Result<()> {  // 返回 Result 讓main可以傳播錯誤
        print!("請輸入: ");
        io::stdout().flush()?;  // 確保提示立即顯示

        let mut msg = String::new();
        io::stdin().read_line(&mut msg)?;  // 錯誤時返回

        println!("你輸入了: {}", msg.trim_end());
        Ok(())
    }
    關鍵區分：unwrap() vs expect()
    方法	         panic 信息	             適用場景
    unwrap()	    自動生成（包含位置信息）	臨时代碼
    expect("msg")	顯示自定義信息 "msg"	  需要上下文時
    ?	            不 panic，傳播錯誤	      函數返回 Result
    可能失敗的原因（觸發 panic）：

    標準輸入已被關閉（如管道關閉）
    讀取過程中发生 I/O 錯誤（磁盤錯誤、中斷信號等）
    msg 記憶體分配失敗（極罕見）
    結論：這個 unwrap() 使得程序在输入异常時直接崩溃，缺乏容錯性。在 CLI 工具或服務器中，應該優雅處理錯誤（如提示用戶重新輸入，或退出時清理資源）。

    */
    println!("Message is {}", msg)
}

/*

//crate
// -- library crate(1)
// -- binary crate(n) <- entry point
*/
