mod blog_app;
mod components;
mod routes;

use crate::blog_app::BlogApp;
use crate::routes::Route;
use dioxus::prelude::*;

const SERVER_URL: &str = "http://localhost:7001";

fn main() {
    launch(App)
}

#[component]
fn App() -> Element {
    use_context_provider(|| Signal::new(BlogApp::new(SERVER_URL.to_owned())));
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/dx-components-theme.css") }

        Router::<Route> {}
    }
}
