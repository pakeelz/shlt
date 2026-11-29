use crate::setup::{desktop::handle_desktop, icon::handle_icon};

mod desktop;
mod icon;

pub async fn setup() {
    if let Err(_e) = handle_icon().await {}
    if let Err(_e) = handle_desktop() {}
}
