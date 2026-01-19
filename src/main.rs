mod app;
mod ui;
mod session;
mod terminal;
mod render;
mod utils;

fn main() {
    // Initialize logger
    utils::logger::setup_logger();
    
    // Initialize Slint window
    ui::window::init_window();
    
    println!("Rusterm starting...");
}
