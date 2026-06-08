#[cfg(test)]
mod tests {
    use personal_std_rs::reactivity::Signal;
    use std::rc::Rc;
    use std::cell::Cell;

    #[test]
    fn test_signal_basic() {
        let signal = Signal::new(10);
        assert_eq!(signal.get(), 10);
        signal.set(20);
        assert_eq!(signal.get(), 20);
    }

    #[test]
    fn test_multiple_subscribers() {
        let signal = Signal::new(1);
        let count1 = Rc::new(Cell::new(0));
        let count2 = Rc::new(Cell::new(0));

        let c1 = count1.clone();
        signal.subscribe(move |v| c1.set(c1.get() + v));
        assert_eq!(count1.get(), 1);

        let c2 = count2.clone();
        signal.subscribe(move |v| c2.set(c2.get() + v * 2));
        assert_eq!(count2.get(), 2);

        signal.set(2);
        assert_eq!(count1.get(), 1 + 2);
        assert_eq!(count2.get(), 2 + 4);

        signal.set(3);
        assert_eq!(count1.get(), 3 + 3);
        assert_eq!(count2.get(), 6 + 6);
    }

    #[test]
    fn test_nested_signals() {
        let outer = Signal::new(Signal::new(1));
        let result = Rc::new(Cell::new(0));

        let res_clone = result.clone();
        outer.subscribe(move |inner| {
            let res_inner = res_clone.clone();
            inner.subscribe(move |val| {
                res_inner.set(*val);
            });
        });

        assert_eq!(result.get(), 1);

        outer.get().set(100);
        assert_eq!(result.get(), 100);

        let new_inner = Signal::new(500);
        outer.set(new_inner);
        assert_eq!(result.get(), 500);
    }

    #[test]
    fn test_circular_update_safety() {
        // This test ensures we don't crash if a signal update triggers another update
        // though we don't have explicit batching/loop prevention yet.
        let s1 = Signal::new(1);
        let s2 = Signal::new(2);

        let s2_clone = s2.clone();
        s1.subscribe(move |v| {
            if *v == 10 {
                s2_clone.set(20);
            }
        });

        s1.set(10);
        assert_eq!(s2.get(), 20);
    }
}
