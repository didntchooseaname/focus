#[cfg(debug_assertions)]
thread_local! {
    static DRAWN: std::cell::RefCell<std::collections::BTreeMap<&'static str, usize>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

#[inline(always)]
pub fn count(view: &'static str) {
    #[cfg(debug_assertions)]
    DRAWN.with_borrow_mut(|drawn| *drawn.entry(view).or_default() += 1);
    #[cfg(not(debug_assertions))]
    let _ = view;
}

#[cfg(debug_assertions)]
pub fn take() -> std::collections::BTreeMap<&'static str, usize> {
    DRAWN.take()
}

#[cfg(not(debug_assertions))]
pub fn take() -> std::collections::BTreeMap<&'static str, usize> {
    Default::default()
}
