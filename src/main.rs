mod mouse;
mod protocol;

use futures_util::StreamExt;
use mouse::MouseController;
use protocol::ClientMessage;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;

#[tokio::main]
async fn main() {
    let addr = "0.0.0.0:8080";

    println!("====================================");
    println!(" Remote Mouse Server");
    println!(" Listening on ws://{}", addr);
    println!("====================================");

    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind");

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

        // Enigo lives only in this connection.
        // This avoids the Send problem on macOS.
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