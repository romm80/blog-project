use derive_more::{From, Into};
use serde::Deserialize;

#[derive(Default, From, Into, Deserialize, Debug, Copy, Clone, Eq, PartialEq)]
pub struct UserId(pub i64);

#[derive(Default, From, Into, Deserialize, Debug, Copy, Clone, Eq, PartialEq)]
pub struct PostId(pub i64);
