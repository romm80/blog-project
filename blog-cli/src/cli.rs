use clap::{Parser, Subcommand};

pub fn parse() -> Cli {
    Cli::parse()
}

#[derive(Parser)]
#[command(name = "Blog", about = "Blog cli-утилита", version)]
pub struct Cli {
    #[arg(short, long, help = "Использовать grpc")]
    pub grpc: bool,
    #[arg(short, long, help = "Адрес сервера")]
    pub server: Option<String>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Регистрация нового пользователя
    Register {
        #[arg(short, long, help = "Имя пользователя")]
        username: String,
        #[arg(short, long, help = "Email пользователя")]
        email: String,
        #[arg(short, long, help = "Пароль пользователя")]
        password: String,
    },
    /// Аутентификация пользователя
    Login {
        #[arg(short, long, help = "Имя пользователя")]
        username: String,
        #[arg(short, long, help = "Пароль пользователя")]
        password: String,
    },
    /// Создать новый пост
    CreatePost {
        #[arg(short, long, help = "Заголовок поста")]
        title: String,
        #[arg(short, long, help = "Содержимое поста")]
        content: String,
    },
    /// Получить пост
    GetPost {
        #[arg(short, long, help = "ID поста")]
        id: i64,
    },
    /// Обновить пост
    UpdatePost {
        #[arg(short, long, help = "ID поста")]
        id: i64,
        #[arg(short, long, help = "Заголовок поста")]
        title: Option<String>,
        #[arg(short, long, help = "Содержимое поста")]
        content: Option<String>,
    },
    /// Удалить пост
    DeletePost {
        #[arg(short, long, help = "ID поста")]
        id: i64,
    },
    /// Список постов
    ListPosts {
        #[arg(short, long, help = "Количество постов", default_value_t = 10)]
        limit: i64,
        #[arg(short, long, help = "С какого поста выводить", default_value_t = 0)]
        offset: i64,
    },
}
