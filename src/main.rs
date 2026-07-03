use futures_util::StreamExt;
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

        tokio::spawn(async move {
            let ws_stream = accept_async(stream)
                .await
                .expect("WebSocket handshake failed");

            println!("WebSocket established.");

            let (_write, mut read) = ws_stream.split();

            while let Some(message) = read.next().await {
                match message {
                    Ok(msg) => {
                        if msg.is_text() {
                            println!("Received: {}", msg.to_text().unwrap());
                        }

                        if msg.is_binary() {
                            println!("Received binary data");
                        }

                        if msg.is_close() {
                            println!("Client disconnected");
                            break;
                        }
                    }

                    Err(e) => {
                        println!("Error: {}", e);
                        break;
                    }
                }
            }
        });
    }
}