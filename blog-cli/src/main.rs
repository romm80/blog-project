use crate::cli::Command;
use blog_client::transport::{CreatePostDTO, LoginDTO, PaginationDTO, RegisterDTO, UpdatePostDTO};
use blog_client::BlogClient;
use serde::Deserialize;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};

mod cli;

const TOKEN_FILE: &str = ".blog_token";

#[derive(Deserialize, Debug)]
pub struct Env {
    pub http_host: String,
    pub http_port: u16,
    pub grpc_host: String,
    pub grpc_port: u16,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let env = envy::from_env::<Env>()?;
    let args = cli::parse();

    let transport = if args.grpc {
        blog_client::transport::Transport::Grpc(
            args.server
                .unwrap_or(format!("http://{}:{}", env.grpc_host, env.grpc_port)),
        )
    } else {
        blog_client::transport::Transport::Http(
            args.server
                .unwrap_or(format!("http://{}:{}", env.http_host, env.http_port)),
        )
    };
    let mut client = BlogClient::new(transport, read_token().unwrap_or("".to_string())).await?;

    match args.command {
        Command::Register {
            username,
            email,
            password,
        } => {
            let res = client
                .register(RegisterDTO {
                    username,
                    email,
                    password,
                })
                .await;
            match res {
                Ok(r) => {
                    println!("{:#?}", r);
                    match write_token(r.token) {
                        Ok(_) => {}
                        Err(e) => eprintln!("write token error: {}", e),
                    }
                }
                Err(e) => eprintln!("error registering user: {}", e),
            }
        }
        Command::Login { username, password } => {
            let res = client.login(LoginDTO { username, password }).await;
            match res {
                Ok(r) => {
                    println!("{:#?}", r);
                    match write_token(r.token) {
                        Ok(_) => {}
                        Err(e) => eprintln!("write token error: {}", e),
                    }
                }
                Err(e) => eprintln!("error logging in: {}", e),
            }
        }
        Command::CreatePost { title, content } => {
            match client.create_post(CreatePostDTO { title, content }).await {
                Ok(r) => println!("{:#?}", r),
                Err(e) => eprintln!("error creating post: {}", e),
            }
        }
        Command::GetPost { id } => {
            let res = client.get_post(id).await;
            match res {
                Ok(r) => println!("{:#?}", r),
                Err(e) => eprintln!("error getting post: {}", e),
            }
        }
        Command::UpdatePost { id, title, content } => {
            let res = client
                .update_post(id, UpdatePostDTO { title, content })
                .await;
            match res {
                Ok(r) => println!("{:#?}", r),
                Err(e) => eprintln!("error updating post: {}", e),
            }
        }
        Command::DeletePost { id } => match client.delete_post(id).await {
            Ok(_) => println!("deleted post: {id}"),
            Err(e) => eprintln!("error deleting post: {}", e),
        },
        Command::ListPosts { limit, offset } => {
            let res = client.list_posts(PaginationDTO { limit, offset }).await;
            match res {
                Ok(r) => println!("{:#?}", r),
                Err(e) => eprintln!("error listing posts: {}", e),
            }
        }
    }
    Ok(())
}

fn read_token() -> anyhow::Result<String> {
    let file = File::open(TOKEN_FILE)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    Ok(line.trim().to_string())
}

fn write_token(token: String) -> anyhow::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(true)
        .open(TOKEN_FILE)?;

    file.write_all(token.as_bytes())?;
    file.flush()?;
    Ok(())
}
