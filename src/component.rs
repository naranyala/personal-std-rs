use web_sys::Element;

pub trait Component {
    fn render(&self) -> Element;
}

pub fn mount<C: Component>(parent: &Element, component: C) {
    parent
        .append_child(&component.render())
        .expect("failed to mount component");
}
