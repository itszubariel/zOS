pub mod hid;
pub mod msc;
pub mod xhci;

pub fn init() -> usize {
    if !xhci::init() {
        return 0;
    }
    xhci::count()
}

pub fn poll() {
    xhci::poll();
}

pub fn list() -> alloc::vec::Vec<alloc::string::String> {
    xhci::list()
}

pub fn present() -> bool {
    xhci::present()
}

pub fn devices() -> usize {
    xhci::count()
}
