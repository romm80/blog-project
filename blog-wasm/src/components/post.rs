use crate::blog_app::BlogApp;
use crate::components::api;
use crate::components::button::{Button, ButtonVariant};
use crate::routes::Route;
use dioxus::prelude::*;
use gloo_net::http::Request;

#[component]
pub fn Post(id: i64) -> Element {
    let nav = navigator();
    let app = use_context::<Signal<BlogApp>>();

    let post_resource = use_resource(move || async move {
        Request::get(&format!("{}/api/posts/{}", app.read().get_server_url(), id))
            .send()
            .await?
            .json::<api::Post>()
            .await
    });

    rsx! {
        match &*post_resource.read() {
            Some(Ok(post)) => rsx! {{
                let date = post.created_at.format("%d %b %Y").to_string();
                let post_id = post.id;
                let is_author = app.read().is_author(post.author_id);

                rsx!{
                    article {
                        h1 { "{post.title}" }
                        p { class: "meta", "Автор: {post.author_id} • {date}" }
                        div { class: "content", "{post.content}" }

                        Button {
                            variant: ButtonVariant::Primary,
                            disabled: !is_author,
                            onclick: move |_| {
                                nav.push(Route::UpdatePost { id: post_id });
                            },
                            "Редактировать пост",
                        }
                    }
                }
            }},
            Some(Err(e)) => rsx! { p { "Ошибка: {e}" } },
            None => rsx! { p { "Загрузка..." } },
        }
    }
}
