use super::api;
use crate::{
    blog_app::BlogApp,
    components::{
        api::AuthResponse,
        button::{Button, ButtonVariant},
        input, label, separator,
    },
    routes::Route,
};
use dioxus::prelude::*;
use gloo_net::http::Request;

#[component]
pub fn Register() -> Element {
    let nav = navigator();
    let mut app = use_context::<Signal<BlogApp>>();
    let mut error = use_signal(|| None::<String>);

    let mut username = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);

    rsx! {
        h1 {"Регистрация"}

        div {
            label::Label {
                html_for: "username", "Имя пользователя",
            }
            input::Input {
                id: "username",
                value: "{username}",
                oninput: move |e: FormEvent| { username.set(e.value())},
                placeholder: "username",
            }

            separator::Separator {
                style: "margin: 15px 0; width: 25%;",
                horizontal: true,
                decorative: true,
            }

            label::Label {
                html_for: "email", "Email",
            }
            input::Input {
                id: "email",
                value: "{email}",
                oninput: move |e: FormEvent| { email.set(e.value())},
                placeholder: "m@example.com",
            }

            separator::Separator {
                style: "margin: 15px 0; width: 25%;",
                horizontal: true,
                decorative: true,
            }

            label::Label {
                html_for: "password", "Пароль",
            }
            input::Input {
                r#type: "password",
                autocomplete: "new-password",
                id: "password",
                value: "{password}",
                oninput: move |e: FormEvent| { password.set(e.value())},
            }

            separator::Separator {
                style: "margin: 15px 0; width: 25%;",
                horizontal: true,
                decorative: true,
            }

            Button {
                variant: ButtonVariant::Primary,
                onclick: move |_| {
                    error.set(None::<String>);

                    if username.read().trim().is_empty() || password.read().trim().is_empty() || email.read().trim().is_empty() {
                        error.set(Some("Заполните все поля".to_string()));
                        return;
                    }

                    spawn(async move {
                        let r = api::RegisterRequest {
                            username: username.read().clone(),
                            email: email.read().clone(),
                            password: password.read().clone(),
                        };
                        let response = Request::post(format!("{}/api/auth/register", app.read().get_server_url()).as_str())
                            .json(&r)
                            .unwrap()
                            .send()
                            .await;

                        match response {
                            Ok(resp) if resp.ok() => {
                                match resp.json::<AuthResponse>().await {
                                    Ok(r) => {
                                        app.write().set_token(r.token);
                                        nav.push(Route::Home {});
                                    }
                                    Err(e) => {
                                        error.set(Some(format!("Ошибка {e}")));
                                    }
                                }
                            }
                            Ok(resp) => {
                                error.set(Some(format!("Ошибка {}: {}", resp.status(), resp.text().await.unwrap_or_default())));
                            }
                            Err(e) => {
                                error.set(Some(format!("Ошибка {e}")));
                            }
                        }
                    });
                },
                "Регистрация",
            }
        }
        if let Some(err) = error.read().as_ref() {
            p { style: "color: red;", "{err}" }
        }
    }
}
