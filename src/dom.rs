use web_sys::{Document, Element, HtmlElement, window};

/// Returns the global `window` object.
///
/// # Panics
/// Panics if no global `window` exists (e.g., when not running in a browser).
pub fn window_ext() -> web_sys::Window {
    window().expect("no global `window` exists")
}

/// Returns the `document` object from the current window.
///
/// # Panics
/// Panics if the window does not have a document.
pub fn document_ext() -> Document {
    window_ext()
        .document()
        .expect("should have a document on window")
}

/// Returns the `body` element of the current document.
///
/// # Panics
/// Panics if the document does not have a body.
pub fn body_ext() -> HtmlElement {
    document_ext().body().expect("document should have a body")
}

/// Creates a new HTML element with the specified tag name.
///
/// # Panics
/// Panics if the element cannot be created.
pub fn create_element(tag: &str) -> Element {
    document_ext()
        .create_element(tag)
        .expect("failed to create element")
}

/// Attempts to find an element by its ID.
pub fn get_element_by_id(id: &str) -> Option<Element> {
    document_ext().get_element_by_id(id)
}

/// Extension trait for `web_sys::Element` to provide a more fluent API.
pub trait ElementExt {
    /// Sets the text content of the element.
    fn set_text(&self, text: &str);

    /// Appends a child node to this element.
    fn append_child_ext(&self, child: &Node);

    /// Adds an event listener and returns a `Closure` that must be kept alive.
    fn on<F>(&self, event_name: &str, callback: F) -> Closure<dyn FnMut(web_sys::Event)>
    where
        F: FnMut(web_sys::Event) + 'static;
}

use wasm_bindgen::prelude::*;
use web_sys::Node;

impl ElementExt for Element {
    fn set_text(&self, text: &str) {
        self.set_text_content(Some(text));
    }

    fn append_child_ext(&self, child: &Node) {
        self.append_child(child).expect("failed to append child");
    }

    fn on<F>(&self, event_name: &str, callback: F) -> Closure<dyn FnMut(web_sys::Event)>
    where
        F: FnMut(web_sys::Event) + 'static,
    {
        let closure = Closure::new(callback);
        self.add_event_listener_with_callback(event_name, closure.as_ref().unchecked_ref())
            .expect("failed to add event listener");
        closure
    }
}
