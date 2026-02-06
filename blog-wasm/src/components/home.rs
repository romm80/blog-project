use crate::blog_app::BlogApp;
use crate::components::api::ListPosts;
use crate::components::button::{Button, ButtonVariant};
use crate::routes::Route;
use dioxus::prelude::*;
use gloo_net::http::Request;

#[component]
pub fn Home() -> Element {
    let app = use_context::<Signal<BlogApp>>();
    let mut error = use_signal(|| None::<String>);
    let mut page = use_signal(|| 1_i64);
    let mut refresh = use_signal(|| 0_u32);
    let limit = 10_i64;

    let posts_resource = use_resource(move || {
        let offset = (page() - 1) * limit;
        let _ = refresh();
        async move {
            Request::get(
                format!(
                    "{}/api/posts?limit={}&offset={}",
                    app.read().get_server_url(),
                    limit,
                    offset
                )
                .as_str(),
            )
            .send()
            .await?
            .json::<ListPosts>()
            .await
        }
    });

    rsx! {
        div {
            class: "posts-header",
            h1 {"Посты"}

            if app.read().is_authenticated() {
              Link {
                  to: Route::CreatePost {},
                  class: "btn-create",
                  "+ Создать пост"
              }
            }
        }

        match &*posts_resource.read() {
            Some(Ok(data)) => {
                error.set(None::<String>);
                let total_pages = (data.total + limit - 1) / limit;
                rsx!{
                    ul {
                        class: "posts-list",
                        for post in data.posts.iter() {{
                            let post_id = post.id;
                            let post_title = post.title.clone();
                            let post_author = post.author.clone();
                            let post_author_id = post.author_id;
                            let date = post.created_at.format("%d %b %Y").to_string();
                            let is_author = app.read().is_author(post_author_id);

                            rsx!{
                                li {
                                    key:"{post_id}",
                                    Link{ to: Route::Post { id: post_id }, "{post_title}" }
                                    span { class: "author", "{post_author}"}
                                    span { class: "separator", " • " }
                                    span { class: "date", "{date}"}


                                    Button {
                                        variant: ButtonVariant::Destructive,
                                        disabled: !is_author,
                                        onclick: move |_| {
                                            let token = app.read().get_token().to_string();
                                            let server_url = app.read().get_server_url().to_string();

                                            spawn(async move {
                                                let response = Request::delete(format!("{}/api/posts/{}", server_url, post_id).as_str())
                                                    .header("Authorization", &format!("Bearer {}", token))
                                                    .send()
                                                    .await;

                                                match response {
                                                    Ok(resp) if resp.ok() => refresh += 1,
                                                    Ok(resp) => {
                                                        error.set(Some(format!("Ошибка {}: {}", resp.status(), resp.text().await.unwrap_or_default())));
                                                    }
                                                    Err(e) => {
                                                        error.set(Some(format!("Ошибка {e}")));
                                                    }
                                                }
                                            });
                                        },
                                        "✕"
                                    }
                                }
                            }
                        }}
                    }
                    div {
                        class: "pagination",
                        Button {
                            disabled: page() <= 1,
                            onclick: move |_| {
                                if page()  > 1 { page -=1 }
                            },
                            "← Назад" }
                        span { "Страница {page}" }
                        Button {
                            disabled: page() >= total_pages,
                            onclick: move |_| {
                                if page() < total_pages { page += 1}
                            },
                            "Вперёд →" }
                    }
                }
            },
            Some(Err(e)) => rsx! { p { "Ошибка: {e}" } },
            None => rsx! { p { "Загрузка..." } },
        }
    }
}
