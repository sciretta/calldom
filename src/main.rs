use axum::{
    Router,
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    routing::get,
};
use futures::{sink::SinkExt, stream::StreamExt};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let state = Arc::new(Mutex::new(HashMap::new()));
    let app = Router::new().route(
        "/ws",
        get(move |ws: WebSocketUpgrade| {
            let state = state.clone();
            async move { ws.on_upgrade(|socket| handle_socket(socket, state)) }
        }),
    );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Servidor WebSocket escuchando en ws://localhost:3000/ws");
    axum::serve(listener, app).await.unwrap();
}

struct Channel {
    a_tx: Option<mpsc::UnboundedSender<Message>>,
    b_tx: Option<mpsc::UnboundedSender<Message>>,
}

async fn handle_socket(ws: WebSocket, state: Arc<Mutex<HashMap<String, Channel>>>) {
    let (mut ws_sender, mut ws_receiver) = ws.split();

    let mut rx = None;
    let mut id = String::new();
    let mut channel_code = String::new();

    println!("Nuevo cliente conectado");

    {
        let mut found = false;
        let mut clients = state.lock().unwrap();

        for (key, channel) in clients.iter_mut() {
            if channel.b_tx.is_none() {
                let (tx, rx_b) = mpsc::unbounded_channel::<Message>();
                channel.b_tx = Some(tx);
                rx = Some(rx_b);
                found = true;
                id = "B".to_string();
                channel_code = key.clone();
                break;
            }
        }

        if !found {
            let (tx, rx_a) = mpsc::unbounded_channel::<Message>();
            let random_code = gen_random_code();
            clients.insert(
                random_code.clone(),
                Channel {
                    a_tx: Some(tx),
                    b_tx: None,
                },
            );
            rx = Some(rx_a);
            id = "A".to_string();
            channel_code = random_code;
        }
    }

    println!("Cliente {} conectado al canal {}", id, channel_code);

    if channel_code.is_empty() {
        ws_sender
            .send(Message::Close(Some(axum::extract::ws::CloseFrame {
                code: 500,
                reason: "No channel available".into(),
            })))
            .await
            .unwrap();
        return;
    }

    let mut rx = rx.expect("rx must be set");

    let id_recv = id.clone();
    let channel_code_recv = channel_code.clone();

    let state_for_close = state.clone();

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_sender.send(msg).await.is_err() {
                break;
            }
        }
    });
    let state2 = state.clone();
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = ws_receiver.next().await {
            if let Message::Binary(bin) = &msg {
                println!(

        "{} received {} bytes",

        id_recv,

        bin.len()

    );
                let clients = state2.lock().unwrap();
                match id_recv.as_str() {
                    "A" => {
                        println!("A -> B");
                        if let Some(tx_b) = &clients.get(&channel_code_recv).unwrap().b_tx {
                            let _ = tx_b.send(Message::Binary(bin.clone()));
                        }
                    }
                    "B" => {
                        println!("B -> A");
                        if let Some(tx_a) = &clients.get(&channel_code_recv).unwrap().a_tx {
                            let _ = tx_a.send(Message::Binary(bin.clone()));
                        }
                    }
                    _ => {}
                }
            } else if let Message::Close(_) = msg {
                break;
            }
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }
    // Al desconectarse uno, cerramos el otro y eliminamos el canal
    {
        let mut clients = state_for_close.lock().unwrap();
        if let Some(channel) = clients.get_mut(&channel_code) {
            match id.as_str() {
                "A" => {
                    if let Some(tx_b) = &channel.b_tx {
                        let _ = tx_b.send(Message::Close(None));
                    }
                }
                "B" => {
                    if let Some(tx_a) = &channel.a_tx {
                        let _ = tx_a.send(Message::Close(None));
                    }
                }
                _ => {}
            }
        }
        // Borrar canal completamente
        clients.remove(&channel_code);
    }

    println!("Cliente {} desconectado", id);
}

fn gen_random_code() -> String {
    nanoid::nanoid!(6)
}
