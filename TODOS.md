# 📝 Development Roadmap

This document tracks the planned features and architectural improvements for `personal-std-rs`.

## 🟥 High Priority (Framework Essentials)
- [ ] **Declarative Macros**: Create a `view!` or `html!` macro to support JSX-like syntax for component rendering.
- [ ] **Routing**: Implement a client-side router with pushState support and nested route definitions.
- [ ] **Derived Signals (Memo)**: Add support for computed signals that update automatically when their dependencies change.
- [ ] **Resource Management**: Implement a structured way to handle async data loading within components.

## 🟨 Medium Priority (Developer Experience)
- [ ] **Global Store**: Create a standardized way to share state across deeply nested components without prop drilling.
- [ ] **Lifecycle Hooks**: Add `on_mount`, `on_unmount`, and `on_update` hooks to the `Component` trait.
- [ ] **CSS-in-Rust**: Explore a typed CSS abstraction to bundle styles with components.
- [ ] **Error Boundaries**: Implement a mechanism to catch and handle rendering errors gracefully.

## 🟩 Low Priority (Polishing)
- [ ] **Server-Side Rendering (SSR)**: Basic support for string-based rendering for SEO optimization.
- [ ] **Benchmarking**: Integration with `criterion` to measure reactivity overhead.
- [ ] **Full-Scale Documentation**: Transition from markdown to a proper `mdbook` site.

---

## ✅ Completed
- [x] Initial Project Structure
- [x] Basic Signal Reactivity
- [x] Element Extension Trait (`ElementExt`)
- [x] Component Mounting System
- [x] Fetch API Wrapper
- [x] Integration Testing Suite
- [x] Professional Documentation & Examples
