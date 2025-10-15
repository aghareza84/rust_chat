use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Login {
    pub user: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Msg {
    pub from: String,
    pub to: Option<String>, // None یعنی broadcast
    pub text: String,
}
