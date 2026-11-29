// IU
pub fn time_now() -> usize {
    let local = chrono::Local::now().format("%d").to_string();
    local.parse().unwrap()
}

pub fn now() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}
