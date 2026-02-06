use super::api;
use crate::components::api::Post;
use crate::{
    blog_app::BlogApp,
    components::{
        button::{Button, ButtonVariant},
        input, label, separator,
    },
    routes::Route,
};
use dioxus::prelude::*;
use gloo_net::http::Request;

#[component]
pub fn UpdatePost(id: i64) -> Element {
    let nav = navigator();
    let app = use_context::<Signal<BlogApp>>();
    let mut error = use_signal(|| None::<String>);

    let mut title = use_signal(String::new);
    let mut content = use_signal(String::new);

    let post_resource = use_resource(move || async move {
        Request::get(&format!("{}/api/posts/{}", app.read().get_server_url(), id))
            .send()
            .await?
            .json::<Post>()
            .await
    });

    use_effect(move || {
        if let Some(Ok(post)) = &*post_resource.read() {
            title.set(post.title.clone());
            content.set(post.content.clone());
        }
    });

    rsx! {
         h1 {"Редактировать пост"}

        div {
            label::Label {
                html_for: "title", "Заголовок",
            }
            input::Input {
                id: "title",
                value: "{title}",
                oninput: move |e: FormEvent| { title.set(e.value())},
            }

            separator::Separator {
                style: "margin: 15px 0; width: 25%;",
                horizontal: true,
                decorative: true,
            }

            label::Label {
                html_for: "content", "Содержание",
            }
            input::Input {
                id: "content",
                value: "{content}",
                oninput: move |e: FormEvent| { content.set(e.value())},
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
                    spawn(async move {
                        let r = api::UpdatePost {
                            title: Some(title.read().clone()),
                            content: Some(content.read().clone()),
                        };
                        let token = app.read().get_token().to_string();
                        let response = Request::put(format!("{}/api/posts/{}", app.read().get_server_url(), id).as_str())
                            .header("Authorization", &format!("Bearer {}", token))
                            .json(&r)
                            .unwrap()
                            .send()
                            .await;

                        match response {
                            Ok(resp) if resp.ok() => {
                                match resp.json::<Post>().await {
                                    Ok(_) => {
                                        nav.push(Route::Post { id });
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
                "Сохранить пост",
            }
        }
    }
}
