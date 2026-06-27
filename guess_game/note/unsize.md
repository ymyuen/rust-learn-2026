The read_line will return the usize

unsize: usize 是 Rust 中一個無符號整數類型，其位元組大小取決於目標平台的架構（編譯時確定）：

1. 集合的長度和索引（最主要用途）

```
let v = vec![10, 20, 30];
println!("長度：{}", v.len());  // len() 返回 usize

// 索引必須是 usize
let first = v[0];  // OK：0 是 usize  literal

```

2. 指標轉換和偏移計算

```
let ptr: *const i32 = &v[0] as *const i32;
//  unsafe {
//      let offset_ptr = ptr.offset(5);  // offset 參數必須是 isize（可正可負）
//      let advance_ptr = ptr.wrapping_add(5);  // 參數必須是 usize（僅正向）
//  }
```

3. 迭代器範圍

```
for i in 0..v.len() {  // 0..v.len() 產生 Range<usize>
    // i 是 usize
}
```
4. 記憶體相關操作

```
use std::mem;

let size = mem::size_of::<i64>();  // 返回 usize
let alignment = mem::align_of::<String>();  // 返回 usize
```

關鍵的特性與限制

✅ 优势

    平台自適應：在 32 位和 64 位系統上都能精確表示最大記憶體對象
    安全索引：強制索引類型與集合長度類型一致，避免隱藏 bug
    高效：在目標平台上是最有效的地址表示方式（直接對應指針大小）

⚠️ 注意事項

    不要用於儲存與記憶體無關的數值

```
// 反模式：年龄用 usize？
let age: usize = 25;  // 可以，但語義錯誤！
// 年龄應使用 u8 或 u32，usize 會隨平台改變大小，
// 序列化到文件或網絡時會出問題
與常數運算需要注意類型轉換


let count = 10;
// 錯誤：無法比較 usize 和 i32
// if count < v.len() { ... }

// 正確：轉換（盡量避免，思考是否設計有問題）
if count < v.len() as u32 { ... }

// 更佳：直接使用相同類型
let count: usize = 10;
if count < v.len() { ... }
```

序列化時可能出問題

1 如果將 usize 保存到文件，在 32/64 位系統間交換時，

2 大小不同會導致讀取錯誤。建議序列化時使用固定大小類型（u32/u64）


usize vs isize vs 固定大小整數

| 類型 | 符號 | 大小 | 主要用途	| 值域（64 位）|
|------|----|----|-----|-----|
|       usize	|    無符號 |	隨平台（4/8 字節）	|  記憶體地址、索引、長度	|    0 ~ 2⁶⁴-1 |
|      isize	|    有符號 |	隨平台（4/8 字節）	| 指針偏移（可正可負）	  |  -2⁶³ ~ 2⁶³-1 |
 |      u32 	 |    無符號	|固定 4 字節	        | 一般計數、ID、年份等	  |  0 ~ 4,294,967,295 |
 |       i32	     |   有符號 |	固定 4 字節	       |  一般整數計算	 | -2,147,483,648 ~ 2,147,483,647 |
選擇指南：
```
        // ✅ 推薦用例：
        let len = vec.len();           // usize（索引、長度）
        let capacity = vec.capacity(); // usize（容量）
        let index = 5;                 // 如果要用作索引，應為 usize
        let ptr_offset = 100;          // 如果要用作指針偏移，應為 isize（可正可負）

        // ❌ 不推薦：
        let user_age: usize = 30;      // 應使用 u8 或 u32
        let score: usize = 95;         // 應使用 u32
```