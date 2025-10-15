use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use serde_json::Value;
use rust_chat::types::{Login, Msg}; // توجه: crate name = rust-chat

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").await.unwrap();
    println!("🚀 Server running on 127.0.0.1:7878");

    let clients: Arc<Mutex<HashMap<String, tokio::net::TcpStream>>> =
        Arc::new(Mutex::new(HashMap::new()));

    loop {
        let (mut socket, addr) = listener.accept().await.unwrap();
        let clients = Arc::clone(&clients);

        tokio::spawn(async move {
            println!("New client: {}", addr);
            let mut buffer = [0u8; 512];
            let mut username = String::new();

            loop {
                let n = match socket.read(&mut buffer).await {
                    Ok(0) => {
                        if !username.is_empty() {
                            clients.lock().unwrap().remove(&username);
                            println!("❌ {} disconnected", username);
                        }
                        return;
                    }
                    Ok(n) => n,
                    Err(_) => return,
                };

                let msg = String::from_utf8_lossy(&buffer[..n]);
                let parsed: Value = serde_json::from_str(&msg)
                    .unwrap_or(serde_json::json!({"cmd": "invalid"}));

                match parsed["cmd"].as_str().unwrap_or("invalid") {
                    "login" => {
                        username = parsed["user"].as_str().unwrap_or("unknown").to_string();
                        clients.lock().unwrap().insert(username.clone(), socket.try_clone().unwrap());
                        println!("✅ {} logged in", username);
                        let res = serde_json::json!({"status": "ok", "msg": format!("Welcome {}", username)});
                        socket.write_all(serde_json::to_string(&res).unwrap().as_bytes()).await.unwrap();
                    }
                    "msg" => {
                        let to = parsed["to"].as_str().unwrap_or("");
                        let text = parsed["text"].as_str().unwrap_or("");
                        let message = serde_json::json!({"from": username, "text": text});
                        let json_str = serde_json::to_string(&message).unwrap();

                        if let Some(target_socket) = clients.lock().unwrap().get_mut(to) {
                            target_socket.write_all(json_str.as_bytes()).await.unwrap();
                        } else {
                            let res = serde_json::json!({"status": "error", "msg": "user not found"});
                            socket.write_all(serde_json::to_string(&res).unwrap().as_bytes()).await.unwrap();
                        }
                    }
                    _ => {
                        let res = serde_json::json!({"status": "error", "msg": "unknown command"});
                        socket.write_all(serde_json::to_string(&res).unwrap().as_bytes()).await.unwrap();
                    }
                }
            }
        });
    }
}
