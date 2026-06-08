use personal_std_rs::*;

pub struct Counter {
    count: Signal<i32>,
}

impl Counter {
    pub fn new() -> Self {
        Self {
            count: Signal::new(0),
        }
    }
}

impl Component for Counter {
    fn render(&self) -> web_sys::Element {
        let div = create_element("div");
        let btn = create_element("button");
        let text = create_element("p");

        let count = self.count.clone();
        let text_clone = text.clone();

        // Initial text
        text_clone.set_text(&format!("Count: {}", count.get()));

        // Reactive update
        count.subscribe(move |val| {
            text_clone.set_text(&format!("Count: {}", val));
            console_log!("Count updated to: {}", val);
        });

        btn.set_text("Increment");

        // Event handling
        let count_inner = count.clone();
        let _closure = btn.on("click", move |_| {
            count_inner.set(count_inner.get() + 1);
        });

        // Note: In a real framework, we'd need to manage closure lifetimes.
        // For this example, we'll leak it or just assume it lives as long as the button.
        std::mem::forget(_closure);

        div.append_child_ext(&text.into());
        div.append_child_ext(&btn.into());

        div
    }
}

fn main() {
    console_log!("App starting...");
    let app = Counter::new();
    mount(&body_ext().into(), app);
}
