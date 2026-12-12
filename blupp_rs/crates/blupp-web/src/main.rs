mod app;
mod components;
mod screens;
mod state_ctx;

use app::BluppApp;
use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(BluppApp);
}
