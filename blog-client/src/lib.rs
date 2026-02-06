use crate::error::Error;
use crate::grpc_client::GrpcClient;
use crate::http_client::HttpClient;
use crate::transport::{
    AuthResponseDTO, CreatePostDTO, ListPostsDTO, LoginDTO, PaginationDTO, PostDTO, RegisterDTO,
    Transport, UpdatePostDTO,
};

mod error;
mod grpc_client;
mod http_client;
pub mod transport;

enum Client {
    Http(HttpClient),
    Grpc(GrpcClient),
}

pub struct BlogClient {
    client: Client,
    token: String,
}

impl BlogClient {
    pub async fn new(transport: Transport, token: String) -> anyhow::Result<Self> {
        match transport {
            Transport::Http(addr) => Ok(Self {
                client: Client::Http(HttpClient::new(addr)),
                token,
            }),
            Transport::Grpc(addr) => Ok(Self {
                client: Client::Grpc(GrpcClient::new(addr).await?),
                token,
            }),
        }
    }
}

/// Макрос для диспетчеризации вызовов между HTTP и gRPC транспортами.
/// Избавляет от дублирования match-выражений в каждом методе BlogClient:
/// вместо ручного match по Client::Http/Client::Grpc в каждом методе,
/// `dispatch!(self, method(args))` генерирует match и await автоматически.
macro_rules! dispatch {
    ($self:ident, $call:ident($($args:tt)*)) => {
        match &mut $self.client {
            Client::Http(c) => c.$call($($args)*).await,
            Client::Grpc(c) => c.$call($($args)*).await,
        }
    };
}

impl BlogClient {
    pub fn set_token(&mut self, token: &str) {
        self.token = token.to_string();
    }

    pub fn get_token(&self) -> String {
        self.token.clone()
    }

    pub async fn register(&mut self, req: RegisterDTO) -> Result<AuthResponseDTO, Error> {
        let res = dispatch!(self, register(req))?;
        self.set_token(res.token.as_str());
        Ok(res)
    }

    pub async fn login(&mut self, req: LoginDTO) -> Result<AuthResponseDTO, Error> {
        let res = dispatch!(self, login(req))?;
        self.set_token(res.token.as_str());
        Ok(res)
    }

    pub async fn create_post(&mut self, req: CreatePostDTO) -> Result<PostDTO, Error> {
        let token = self.get_token();
        Ok(dispatch!(self, create_post(req, token))?)
    }

    pub async fn get_post(&mut self, id: i64) -> Result<PostDTO, Error> {
        Ok(dispatch!(self, get_post(id))?)
    }

    pub async fn update_post(&mut self, id: i64, req: UpdatePostDTO) -> Result<PostDTO, Error> {
        let token = self.get_token();
        Ok(dispatch!(self, update_post(id, req, token))?)
    }

    pub async fn delete_post(&mut self, id: i64) -> Result<(), Error> {
        let token = self.get_token();
        Ok(dispatch!(self, delete_post(id, token))?)
    }

    pub async fn list_posts(&mut self, params: PaginationDTO) -> Result<ListPostsDTO, Error> {
        Ok(dispatch!(self, list_posts(params))?)
    }
}
