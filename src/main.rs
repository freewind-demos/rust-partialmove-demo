fn main() {
    println!("=== Rust 部分移动演示 ===\n");

    // 1. 结构体的部分移动
    println!("--- 结构体部分移动 ---");
    struct Person {
        name: String,
        age: u32,
    }

    let person = Person {
        name: String::from("Alice"),
        age: 30,
    };

    // 移动 name，但 age 可以继续使用
    let name = person.name;
    // println!("{:?}", person); // 错误！person.name 已被移动
    println!("name: {}", name);
    println!("age: {}", person.age); // age 是 Copy 类型，仍然有效

    // 2. 解构时部分移动
    println!("\n--- 解构时部分移动 ---");
    let p = Person {
        name: String::from("Bob"),
        age: 25,
    };

    let Person { name, age } = p;
    // println!("{:?}", p); // 错误！
    println!("name: {}, age: {}", name, age);

    // 3. 解构 + 模式匹配
    println!("\n--- 解构 + 模式匹配 ---");
    let msg = Message::Move { x: 10, y: 20 };

    if let Message::Move { x, y } = msg {
        // msg 已被消耗，不能再使用
        println!("移动到 ({}, {})", x, y);
    }

    // 4. 条件移动
    println!("\n--- 条件移动 ---");
    struct Container {
        value: Option<String>,
    }

    let c = Container {
        value: Some(String::from("hello")),
    };

    if let Some(v) = c.value {
        println!("value: {}", v);
        // c.value 已被移动
    }
    // println!("{:?}", c); // 错误！

    // 5. 避免部分移动的方法
    println!("\n--- 避免移动的方法 ---");

    // 方法1：使用引用
    let p2 = Person {
        name: String::from("Carol"),
        age: 28,
    };
    let name_ref = &p2.name;
    println!("name (引用): {}", name_ref);
    println!("person: {:?}", p2);

    // 方法2：使用 clone
    let p3 = Person {
        name: String::from("David"),
        age: 35,
    };
    let name_clone = p3.name.clone();
    println!("name (clone): {}", name_clone);
    println!("person (仍然有效): {:?}", p3);

    // 6. 移动语义的影响
    println!("\n--- 移动语义 ---");
    let s1 = String::from("hello");
    let s2 = s1; // 移动
    // println!("{}", s1); // 错误！
    println!("s2: {}", s2);

    // Copy 类型
    let i1 = 42;
    let i2 = i1; // 复制
    println!("i1: {}, i2: {}", i1, i2); // i1 仍然有效

    println!("\n=== 总结 ===");
    println!("结构体字段可以部分移动");
    println!("移动后原变量不可用");
    println!("Copy 类型不受移动语义影响");
    println!("使用引用或 clone 避免移动");
}

// 用于演示的枚举
#[derive(Debug)]
enum Message {
    Move { x: i32, y: i32 },
    Write(String),
}
