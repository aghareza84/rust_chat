use tokio::net::TcpStream;
use tokio::io::{self, AsyncWriteExt, AsyncReadExt};
use serde_json::json;

#[tokio::main]
async fn main() {
    let mut stream = TcpStream::connect("127.0.0.1:7878").await.unwrap();
    println!("✅ Connected to server!");

    loop {
        print!("Command (login <name>, msg <to> <text>, exit): ");
        io::stdout().flush().await.unwrap();

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap(); // std::io برای stdin

        let parts: Vec<&str> = input.trim().split_whitespace().collect();
        if parts.is_empty() { continue; }

        match parts[0] {
            "exit" => break,
            "login" if parts.len() > 1 => {
                let msg = json!({"cmd": "login", "user": parts[1]});
                send_json(&mut stream, msg).await;
            }
            "msg" if parts.len() > 2 => {
                let to = parts[1];
                let text = parts[2..].join(" ");
                let msg = json!({"cmd": "msg", "to": to, "text": text});
                send_json(&mut stream, msg).await;
            }
            _ => println!("⚠️ Unknown command"),
        }

        let mut buffer = [0u8; 512];
        if let Ok(n) = stream.read(&mut buffer).await {
            if n > 0 {
                let response = String::from_utf8_lossy(&buffer[..n]);
                println!("📩 {}", response.trim());
            }
        }
    }
}

async fn send_json(stream: &mut TcpStream, msg: serde_json::Value) {
    let json_str = serde_json::to_string(&msg).unwrap();
    stream.write_all(json_str.as_bytes()).await.unwrap();
}
