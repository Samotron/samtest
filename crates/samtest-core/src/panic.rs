pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(move |info| {
        if let Some(payload) = info.payload().downcast_ref::<&str>() {
            println!("{}", payload);
        } else if let Some(payload) = info.payload().downcast_ref::<String>() {
            println!("{}", payload);
        } else {
            println!("panic occurred");
        }
    }));
}
