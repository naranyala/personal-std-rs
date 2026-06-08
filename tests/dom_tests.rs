use wasm_bindgen_test::*;
use personal_std_rs::*;
use web_sys::HtmlElement;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn test_create_element() {
    let el = create_element("div");
    assert_eq!(el.tag_name(), "DIV");
}

#[wasm_bindgen_test]
fn test_set_text() {
    let el = create_element("span");
    el.set_text("hello world");
    assert_eq!(el.text_content().unwrap(), "hello world");
}

#[wasm_bindgen_test]
fn test_append_child() {
    let parent = create_element("div");
    let child = create_element("p");
    parent.append_child_ext(&child.into());
    // Element doesn't have child_nodes directly, but Node does
    let node: web_sys::Node = parent.into();
    assert_eq!(node.child_nodes().length(), 1);
}

#[wasm_bindgen_test]
fn test_mount() {
    struct Dummy;
    impl Component for Dummy {
        fn render(&self) -> web_sys::Element {
            let el = create_element("section");
            el.set_id("dummy-component");
            el
        }
    }

    let body = body_ext();
    mount(&body.into(), Dummy);
    
    let found = get_element_by_id("dummy-component");
    assert!(found.is_some());
    assert_eq!(found.unwrap().tag_name(), "SECTION");
}

#[wasm_bindgen_test]
fn test_event_handling() {
    let btn = create_element("button");
    let clicked = std::rc::Rc::new(std::cell::Cell::new(false));
    
    let clicked_clone = clicked.clone();
    let _closure = btn.on("click", move |_| {
        clicked_clone.set(true);
    });

    // Simulate click
    let event = web_sys::Event::new("click").unwrap();
    btn.dispatch_event(&event).unwrap();
    
    assert!(clicked.get());
    std::mem::forget(_closure);
}
