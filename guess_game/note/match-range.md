## Rust 中的 **Range（范围）** 类型概览（中文）

在 Rust 里，**Range** 系列类型用于描述 **区间**（开始、结束、是否包含端点）并且几乎所有带 “..” 语法的表达式都会被编译成这些结构体。它们广泛用于：

- **迭代**（`for i in 0..10`）  
- **切片索引**（`&arr[2..5]`）  
- **模式匹配**（`match x { 0..=3 => … }`）  
- **函数参数**（接受任意范围的函数）  

下面从 **基本语法**、**核心结构体**、**常用方法**、**高级用法** 四个层次系统化介绍。

---

<details>
<summary>📚 1️⃣ Rust 中的所有 Range 结构体（展开查看）</summary>

| 类型 | 含义 | 语法示例 | 关键字段 |
|------|------|----------|-----------|
| `std::ops::Range<T>` | **左闭右开**（`[start, end)`） | `a..b` | `start: T, end: T` |
| `std::ops::RangeInclusive<T>` | **左闭右闭**（`[start, end]`） | `a..=b` | `start: T, end: T` |
| `std::ops::RangeFrom<T>` | **左闭右无穷**（`[start, ∞)`） | `a..` | `start: T` |
| `std::ops::RangeTo<T>` | **左无穷右开**（`(-∞, end)`） | `..b` | `end: T` |
| `std::ops::RangeToInclusive<T>` | **左无穷右闭**（`(-∞, end]`） | `..=b` | `end: T` |
| `std::ops::RangeFull` | **全范围**（`(..)`） | `..` | （无字段） |
| `std::ops::RangeStep<T>`（实验性） | **带步长的范围**（`range(start..end).step_by(step)`）| `range(0..10).step_by(2)` | `start, end, step` （仅在 `std::iter::StepBy` 中出现） |

> **注意**：只有 **`Range`、`RangeInclusive`、`RangeFrom`、`RangeTo`、`RangeToInclusive`** 实现了 **`Iterator`**（或通过 `step_by` 转换后），其它类型（如 `RangeFull`）仅作 **切片索引** 使用。

</details>

---

## 2️⃣ 基础语法与编译结果

| 表达式 | 编译后对应的结构体 | 说明 |
|--------|-------------------|------|
| `a..b` | `std::ops::Range { start: a, end: b }` | 左闭右开，常用于 **`for` 循环**、`slice`、`Iterator` |
| `a..=b` | `std::ops::RangeInclusive { start: a, end: b }` | 左闭右闭，**包含**结束值 |
| `a..` | `std::ops::RangeFrom { start: a }` | 从 `a` 开始到 **无限**（在迭代时会受 `Iterator` 实现的限制） |
| `..b` | `std::ops::RangeTo { end: b }` | 从 **最小**（`0`、`usize::MIN` 等）到 `b`（不含） |
| `..=b` | `std::ops::RangeToInclusive { end: b }` | 包含 `b` |
| `..` | `std::ops::RangeFull` | 完全切片，如 `&arr[..]`，等价于 `&arr[0..arr.len()]` |

> **示例**（编译后打印结构体）：

```rust
fn main() {
    let r = 3..8;                     // Range<i32>
    println!("{:?}", r);              // Range { start: 3, end: 8 }

    let ri = 3..=8;                  // RangeInclusive<i32>
    println!("{:?}", ri);             // 3..=8 (Display 实现)
}
```

---

## 3️⃣ Range 作为 **Iterator**（迭代器）

### 3.1 `Range` 与 `RangeInclusive` 实现 `Iterator`

```rust
for i in 0..5 {          // 0,1,2,3,4
    println!("{}", i);
}

for i in 0..=5 {         // 0,1,2,3,4,5
    println!("{}", i);
}
```

- `Range` 的 **`next()`** 返回 `Some(start)` 并把 `start += 1`（对整数或实现 `Step` 的类型），直到 `start == end` 时返回 `None`。
- `RangeInclusive` 在内部使用 **`step_by(1)`** 并且在结束时会 **包括** `end`。

### 3.2 常用迭代适配器

| 方法 | 作用 | 示例 |
|------|------|------|
| `step_by(step)` | 每隔 `step` 步取一次 | `for i in (0..10).step_by(2) { … }`  → `0,2,4,6,8` |
| `rev()` | 逆向迭代（只对 `Range`） | `(0..5).rev()` → `4,3,2,1,0` |
| `enumerate()` | 同时返回索引 | `for (idx, val) in (10..15).enumerate() { … }` |
| `map(f)` | 对每个元素映射 | `(0..5).map(|x| x * x).collect::<Vec<_>>()` |
| `filter(pred)` | 过滤 | `(0..10).filter(|x| x % 2 == 0).collect::<Vec<_>>()` |

> **注意**：`step_by` 参数必须 `> 0`，否则运行时会 panic。

---

## 4️⃣ Range 在 **切片** 与 **索引** 中的使用

### 4.1 基本切片

```rust
let arr = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

let part = &arr[2..5];    // &[i32] = &[2, 3, 4]
let part_inc = &arr[2..=5]; // &[i32] = &[2, 3, 4, 5]
let from = &arr[4..];     // &[i32] = &[4, 5, 6, 7, 8, 9]
let to = &arr[..4];       // &[i32] = &[0, 1, 2, 3]
let full = &arr[..];      // 完全切片，等价于 &arr[0..arr.len()]
```

- 切片的 **范围类型** 必须实现 `SliceIndex`（`Range`、`RangeFrom`、`RangeTo`、`RangeFull`、`RangeInclusive` 都实现了）。
- 运行时会检查 **边界**（如果超出会 panic）。

### 4.2 `RangeFull` 的特殊意义

`..` 本身不携带任何信息，编译器会把它替换成 **`RangeFull`**，用于 **完整切片**：

```rust
let v = vec![1, 2, 3];
let clone = &v[..]; // 等价于 &v[0..v.len()]
```

---

## 5️⃣ Range 在 **模式匹配** 中的作用

Rust 允许在 `match`、`if let` 等模式中直接使用 **范围模式**：

```rust
fn describe(x: i32) -> &'static str {
    match x {
        0..=9 => "个位数",
        10..=99 => "两位数",
        _ => "三位数及以上",
    }
}
```

- **模式范围** 只能用于 **整数、字符、以及实现了 `Step` 的类型**（实际上只支持整数和字符）。
- **`_`** 表示 **“其余所有情况”**。

### 5.1 使用 `..`（左无穷）和 `..=`（左无穷右闭）

```rust
match value {
    ..=0 => "负数或零",
    1..=10 => "1~10",
    11.. => "大于等于 11",
}
```

---

## 6️⃣ 自定义函数接受任意 **Range 类型**（使用 `?Sized`）

如果你希望函数能接受 **任意范围**（无论是 `Range`、`RangeInclusive`、`RangeFrom` 等），可以使用 **泛型约束**：

```rust
use std::ops::{RangeBounds, Bound};

fn sum_range<R>(range: R) -> i32
where
    R: RangeBounds<i32>,
{
    let start = match range.start_bound() {
        Bound::Included(&s) => s,
        Bound::Excluded(&s) => s + 1,
        Bound::Unbounded => i32::MIN,
    };
    let end = match range.end_bound() {
        Bound::Included(&e) => e + 1,
        Bound::Excluded(&e) => e,
        Bound::Unbounded => i32::MAX,
    };

    (start..end).sum()
}

fn main() {
    assert_eq!(sum_range(3..7), 3 + 4 + 5 + 6);
    assert_eq!(sum_range(..5), 0 + 1 + 2 + 3 + 4);
    assert_eq!(sum_range(2..=4), 2 + 3 + 4);
}
```

- **`RangeBounds`** 是一个 **trait**，为所有 `Range*` 类型提供统一的 `start_bound()`、`end_bound()` 方法。
- 通过 `?Sized`（或直接不写）可接受 **任意实现了 `RangeBounds` 的类型**，不需要事先知道具体是哪一种。

---

## 7️⃣ 与 `Iterator::step_by`、`std::iter::Step` 的配合（Rust 1.71+）

从 Rust 1.71 开始，**`Step`** trait 成为 **公共 API**，允许自定义类型支持 **步长迭代**。如果你实现了 `Step`，就可以像整数一样使用 `Range` 的 `step_by`：

```rust
use std::iter::Step;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct MyNum(i32);

impl Step for MyNum {
    fn steps_between(start: &Self, end: &Self) -> Option<usize> {
        if start.0 <= end.0 {
            Some(((end.0 - start.0) as usize))
        } else {
            None
        }
    }
    fn forward_checked(start: Self, count: usize) -> Option<Self> {
        Some(MyNum(start.0 + count as i32))
    }
    fn backward_checked(start: Self, count: usize) -> Option<Self> {
        Some(MyNum(start.0 - count as i32))
    }
}

fn main() {
    let r = (MyNum(0)..MyNum(10)).step_by(3);
    for v in r {
        println!("{:?}", v); // MyNum(0), MyNum(3), MyNum(6), MyNum(9)
    }
}
```

> 这展示了 **自定义步长** 与 **Range** 的强大组合潜力。

---

## 8️⃣ 常见错误与调试技巧

| 错误场景 | 编译错误示例 | 可能原因 | 解决办法 |
|----------|--------------|----------|----------|
| `let r = 1..;` 后直接使用 `r` 作为 `Iterator` | `error[E0277]: the trait bound `RangeFrom<_>: Iterator` is not satisfied` | `RangeFrom` 本身不实现 `Iterator`（只有在 `step_by` 等适配器后才可迭代） | 使用 `for i in (1..).take(10) { … }` 或显式提供结束边界 |
| 在 `match` 中使用 `0..10`（非 `..=`）| `error[E0054]: irrefutable pattern` | **范围模式** 必须使用 `..=`（闭区间） 或 `..`（左无穷） | 改为 `0..=9` 或 `0..10 if x < 10` |
| 越界切片 `&arr[5..2]` | `thread 'main' panicked at 'range start > end'` | **起始大于结束**（左闭右开必须 `start <= end`） | 确保 `start <= end`，或使用 `if start < end { … }` 进行检查 |
| 想把 `RangeFull` 用作迭代器 | `error[E0277]: the trait bound `RangeFull`: Iterator` | `RangeFull` **不实现** `Iterator`，只能用于切片 | 使用 `0..vec.len()` 替代 `..` 进行迭代 |

---

## 9️⃣ 小结

| 概念 | 关键点 |
|------|--------|
| **Range 系列** | `Range`（左闭右开）与 `RangeInclusive`（左闭右闭）是最常用的迭代器；`RangeFrom`、`RangeTo`、`RangeToInclusive`、`RangeFull` 主要用于 **切片** 与 **模式匹配** |
| **迭代** | `for i in start..end` 自动得到 `Iterator`；可配合 `step_by`、`rev`、`enumerate`、`filter` 等链式适配器 |
| **切片** | `&arr[range]` 中的 `range` 必须实现 `SliceIndex`（所有 `Range*` 都实现） |
| **模式匹配** | `match x { a..=b => … }` 用于**值域匹配**，只能用于整数或字符 |
| **通用函数** | 使用 `R: RangeBounds<T>` 接收任意范围；利用 `start_bound` / `end_bound` 统一处理 |
| **自定义 Step** | 通过实现 `std::iter::Step`，让自定义类型也能使用 `step_by` 与 `Range` 迭代 |

> 掌握了 **Range** 的各种形态后，你可以在 **遍历、切片、参数校验、模式匹配** 等场景中写出既简洁又安全的代码。祝你在 Rust 项目里玩转 Range！ 🚀