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
    if msc::take_changed() {
        crate::drivers::block::rescan_usb();
        crate::fs::mount::scan();
    }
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
