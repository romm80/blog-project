use crate::blog_app::BlogApp;
use crate::components::button::Button;
use crate::routes::Route;
use dioxus::prelude::*;

#[component]
pub fn Layout() -> Element {
    let mut app = use_context::<Signal<BlogApp>>();
    let nav = navigator();
    let username = app.read().get_username();

    rsx! {
        header {
            style: "display: flex; justify-content: space-between; padding: 1rem;",

            Link { to: Route::Home {}, "Blog" }

            nav {
                style: "display: flex; gap: 1rem;",

                if app.read().is_authenticated() {
                    span { "{username}, привет!" }
                    Button {
                        onclick: move |_| {
                            app.write().clear_token();
                            nav.push(Route::Home {});
                        },
                        "Выход"
                    }
                } else {
                    Link { to: Route::Login {}, "Войти" }
                    Link { to: Route::Register {}, "Регистрация" }
                }
            }
        }

        main {
            Outlet::<Route> {}
        }
    }
}
