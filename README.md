# Rust Partial Move Demo

## 简介

演示 Rust 结构体的部分移动。

## 基本原理

结构体字段可以部分移动，移动后原变量不可用该字段。

## 启动和使用

```bash
cargo run
```

## 教程

### 部分移动

```rust
let person = Person { name: String::from("Alice"), age: 30 };
let name = person.name;
// person.name 已无效
// person.age 仍然有效（Copy 类型）
```

### 解构时移动

```rust
let Person { name, age } = person;
// person 已无效
```

### 避免移动

```rust
// 使用引用
let name_ref = &person.name;

// 使用 clone
let name_clone = person.name.clone();
```
