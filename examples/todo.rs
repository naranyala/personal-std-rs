use personal_std_rs::*;
use wasm_bindgen::JsCast;

struct TodoApp {
    todos: Signal<Vec<String>>,
    input_value: Signal<String>,
}

impl Component for TodoApp {
    fn render(&self) -> web_sys::Element {
        let container = create_element("div");
        container.set_attribute("style", "padding: 20px; font-family: sans-serif;").unwrap();

        let h1 = create_element("h1");
        h1.set_text("Todo List");
        container.append_child_ext(&h1.into());

        // Input section
        let input_group = create_element("div");
        let input = create_element("input");
        let add_btn = create_element("button");
        add_btn.set_text("Add Todo");

        let input_value = self.input_value.clone();
        let input_clone = input.clone();
        let _input_closure = input.on("input", move |e| {
            let target = e.target().unwrap().dyn_into::<web_sys::HtmlInputElement>().unwrap();
            input_value.set(target.value());
        });
        std::mem::forget(_input_closure);

        let todos = self.todos.clone();
        let input_val_for_add = self.input_value.clone();
        let input_el_for_clear = input.clone();
        let _add_closure = add_btn.on("click", move |_| {
            let val = input_val_for_add.get();
            if !val.trim().is_empty() {
                let mut current = todos.get();
                current.push(val);
                todos.set(current);
                input_val_for_add.set("".to_string());
                input_el_for_clear.dyn_ref::<web_sys::HtmlInputElement>().unwrap().set_value("");
            }
        });
        std::mem::forget(_add_closure);

        input_group.append_child_ext(&input.into());
        input_group.append_child_ext(&add_btn.into());
        container.append_child_ext(&input_group.into());

        // List section
        let list = create_element("ul");
        let list_clone = list.clone();
        let todos_to_sub = self.todos.clone();
        
        todos_to_sub.subscribe(move |all_todos| {
            list_clone.set_text(""); // Clear current
            for todo in all_todos {
                let li = create_element("li");
                li.set_text(todo);
                list_clone.append_child_ext(&li.into());
            }
            console_log!("Todo list updated: {} items", all_todos.len());
        });

        container.append_child_ext(&list.into());
        container
    }
}

fn main() {
    let app = TodoApp {
        todos: Signal::new(vec!["Learn Rust WASM".to_string()]),
        input_value: Signal::new("".to_string()),
    };
    mount(&body_ext().into(), app);
}
