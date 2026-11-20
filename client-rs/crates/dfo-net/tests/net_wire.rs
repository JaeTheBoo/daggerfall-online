//! The wire on real sockets: a local WebSocket server takes a socket [`Wire`] opens, hears its frame, answers one and
//! closes it with a code of the game's own; and a socket to nowhere fails as the browser's does (an error, then 1006).

use dfo_net::wire_io::{SockEvent, Wire};
use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn a_socket_opens_talks_and_hears_its_close() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        let heard = match ws.next().await {
            Some(Ok(Message::Text(t))) => t.as_str().to_string(),
            other => panic!("wanted a text frame, got {other:?}"),
        };
        ws.send(Message::text(format!("{{\"t\":\"echo\",\"was\":{heard}}}")))
            .await
            .unwrap();
        ws.send(Message::Close(Some(CloseFrame {
            code: CloseCode::from(4004),
            reason: "no walls".into(),
        })))
        .await
        .unwrap();
        while ws.next().await.is_some() {}
    });
    let mut wire = Wire::new();
    wire.open(7, format!("ws://{addr}/play"));
    assert_eq!(wire.next().await, Some(SockEvent::Open(7)));
    wire.send(7, "{\"t\":\"hello\"}".into());
    assert_eq!(
        wire.next().await,
        Some(SockEvent::Text(
            7,
            "{\"t\":\"echo\",\"was\":{\"t\":\"hello\"}}".into()
        ))
    );
    assert_eq!(
        wire.next().await,
        Some(SockEvent::Closed(7, 4004, "no walls".into()))
    );
    server.await.unwrap();
}

#[tokio::test]
async fn a_socket_to_nowhere_errs_then_closes_1006() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let mut wire = Wire::new();
    wire.open(1, format!("ws://{addr}/"));
    assert_eq!(wire.next().await, Some(SockEvent::Error(1)));
    assert_eq!(
        wire.next().await,
        Some(SockEvent::Closed(1, 1006, String::new()))
    );
}
