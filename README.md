# 🦀 personal-std-rs

[![Rust](https://img.shields.io/badge/rust-v1.81+-orange.svg)](https://www.rust-lang.org)
[![WASM](https://img.shields.io/badge/wasm-ready-blueviolet.svg)](https://webassembly.org)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](#license)

A high-performance, opinionated standard library designed for building modern WebAssembly-based Single Page Applications (SPAs). This library provides the foundational primitives—reactivity, component traits, and DOM abstractions—required to build custom web frameworks in Rust.

---

## 🚀 Features

- **⚡ Fine-Grained Reactivity**: Signal-based state management that triggers updates only where needed.
- **🏗️ Component Architecture**: A structured trait-based model for UI encapsulation and mounting.
- **🌐 Fluent DOM API**: High-level abstractions over `web-sys` for intuitive element creation and event handling.
- **📡 Type-Safe Networking**: Ergonomic Fetch API wrappers with integrated `serde` support.
- **📜 Console Integration**: Specialized macros for browser-based debugging and performance logging.

---

## 📦 Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
personal-std-rs = { git = "https://github.com/youruser/personal-std-rs" }
```

---

## 🛠️ Architecture Overview

The library is organized into specialized modules to keep your WASM binary lean:

- **`dom`**: Low-level browser interactions and the `ElementExt` trait.
- **`reactivity`**: The `Signal<T>` implementation for state tracking.
- **`component`**: Lifecycle and mounting traits for UI units.
- **`net`**: Async communication layer.
- **`logging`**: Browser-optimized diagnostic tools.

---

## 🏁 Quick Start

```rust
use personal_std_rs::*;

struct Counter {
    value: Signal<i32>,
}

impl Component for Counter {
    fn render(&self) -> web_sys::Element {
        let div = create_element("div");
        let btn = create_element("button");
        
        // Reactive subscription
        let btn_clone = btn.clone();
        self.value.subscribe(move |val| {
            btn_clone.set_text(&format!("Clicked {} times", val));
        });

        // Event binding
        let value = self.value.clone();
        let _on_click = btn.on("click", move |_| value.set(value.get() + 1));
        std::mem::forget(_on_click); // Persist listener

        div.append_child_ext(&btn.into());
        div
    }
}

fn main() {
    mount(&body_ext().into(), Counter { value: Signal::new(0) });
}
```

---

## 🧪 Testing

The library includes a robust test suite covering reactivity logic and browser DOM behavior.

```bash
# Run logic tests
cargo test

# Run browser-based tests (requires wasm-pack)
wasm-pack test --chrome --headless
```

---

## 🗺️ Roadmap

See [TODOS.md](./TODOS.md) for planned features and architectural enhancements.

---

## ⚖️ License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
