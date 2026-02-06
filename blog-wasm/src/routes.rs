use crate::components;
use components::{
    create_post::CreatePost, home::Home, layout::Layout, login::Login, post::Post,
    register::Register, update_post::UpdatePost,
};
use dioxus::prelude::*;

#[derive(Routable, PartialEq, Clone)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Layout)]
        #[route("/")]
        Home {},

        #[route("/login")]
        Login {},

        #[route("/register")]
        Register {},

        #[route("/post/:id")]
        Post { id: i64 },
    
        #[route("/post/new")]
        CreatePost {},

        #[route("/post/:id/edit")]
        UpdatePost {id: i64},
}
