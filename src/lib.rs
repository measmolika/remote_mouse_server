mod mouse;
mod protocol;

use futures_util::StreamExt;
use mouse::MouseController;
use protocol::ClientMessage;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;

pub async fn start_server(addr: String) {
    println!("====================================");
    println!(" Remote Mouse Server");
    println!(" Listening on ws://{}", addr);
    println!("====================================");

    let listener = TcpListener::bind(&addr)
        .await
        .expect("Failed to bind to address");

    loop {
        let (stream, address) = listener
            .accept()
            .await
            .expect("Accept failed");

        println!("Client connected: {}", address);

        let ws_stream = accept_async(stream)
            .await
            .expect("WebSocket handshake failed");

        println!("WebSocket established.");

        let (_write, mut read) = ws_stream.split();
        let mut mouse = MouseController::new();

        while let Some(message) = read.next().await {
            match message {
                Ok(msg) => {
                    if msg.is_text() {
                        let text = msg.to_text().unwrap();
                        println!("Received: {}", text);

                        match serde_json::from_str::<ClientMessage>(text) {
                            Ok(command) => match command {
                                ClientMessage::Move { dx, dy } => {
                                    mouse.move_relative(dx, dy);
                                }
                                ClientMessage::LeftClick => {
                                    mouse.left_click();
                                }
                                ClientMessage::RightClick => {
                                    mouse.right_click();
                                }
                            },
                            Err(e) => {
                                println!("Invalid JSON: {}", e);
                            }
                        }
                    }

                    if msg.is_close() {
                        println!("Client disconnected.");
                        break;
                    }
                }
                Err(e) => {
                    println!("WebSocket error: {}", e);
                    break;
                }
            }
        }

        println!("Waiting for next client...");
    }
}

pub fn spawn_server(addr: &str) -> std::thread::JoinHandle<()> {
    let addr = addr.to_string();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("Failed to create runtime");
        runtime.block_on(async move {
            start_server(addr).await;
        });
    })
}

pub fn run_server_cli() {
    let runtime = tokio::runtime::Runtime::new().expect("Failed to create runtime");
    runtime.block_on(async {
        start_server("0.0.0.0:8080".to_string()).await;
    });
}
