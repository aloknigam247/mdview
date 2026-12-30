use std::future::Future;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use mdview_server::{serve, Asset, Config, Html, LiveEvent, Theme};
use tokio_tungstenite::tungstenite::Message;

async fn bounded(operation: impl Future<Output = ()>) {
    tokio::time::timeout(Duration::from_secs(10), operation)
        .await
        .expect("server test timed out during I/O or shutdown");
}

fn cfg() -> Config {
    Config::new()
        .with_html(Html::new("<p>hello</p>"))
        .with_theme(Theme::default_dark())
        .with_assets([Asset::new(
            "pixel.txt",
            bytes::Bytes::from_static(b"ok"),
            "text/plain",
        )])
}

#[tokio::test]
async fn serves_index() {
    bounded(async {
        let handle = serve(cfg()).await.unwrap();
        let url = format!("http://{}/", handle.addr());

        let response = reqwest::get(&url).await.unwrap();
        assert_eq!(response.status(), 200);
        let body = response.text().await.unwrap();

        assert!(body.contains("<p>hello</p>"));
        assert!(body.contains("__mdview_live"));

        handle.shutdown().await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn serves_theme_and_assets() {
    bounded(async {
        let handle = serve(cfg()).await.unwrap();
        let theme_url = format!("http://{}/theme.css", handle.addr());
        let theme_body = reqwest::get(&theme_url)
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(theme_body.contains("--mdv-fg"));

        let asset_url = format!("http://{}/assets/pixel.txt", handle.addr());
        let asset_body = reqwest::get(&asset_url)
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert_eq!(asset_body, "ok");
        handle.shutdown().await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn ws_pushes_full_then_patch() {
    bounded(async {
        let handle = serve(cfg()).await.unwrap();
        let ws_url = format!("ws://{}/__mdview_live", handle.addr());
        let (mut socket, _resp) = tokio_tungstenite::connect_async(&ws_url).await.unwrap();

        let first = tokio::time::timeout(Duration::from_secs(2), socket.next())
            .await
            .expect("ws recv timeout")
            .expect("stream closed")
            .expect("ws err");
        let text = match first {
            Message::Text(t) => t.to_string(),
            other => panic!("expected text, got {other:?}"),
        };
        let evt: LiveEvent = serde_json::from_str(&text).unwrap();
        match evt {
            LiveEvent::Full { html } => assert!(html.contains("hello")),
            other => panic!("expected full, got {other:?}"),
        }

        handle.updater().push_doc(Html::new("<p>next</p>")).await;

        let next = tokio::time::timeout(Duration::from_secs(2), socket.next())
            .await
            .expect("ws recv timeout")
            .expect("stream closed")
            .expect("ws err");
        let text = match next {
            Message::Text(t) => t.to_string(),
            other => panic!("expected text, got {other:?}"),
        };
        let evt: LiveEvent = serde_json::from_str(&text).unwrap();
        match evt {
            LiveEvent::Patch { html } => assert!(html.contains("next")),
            other => panic!("expected patch, got {other:?}"),
        }

        socket
            .send(Message::Close(None))
            .await
            .expect("close WebSocket");
        drop(socket);
        handle.shutdown().await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn ws_pushes_theme() {
    bounded(async {
        let handle = serve(cfg()).await.unwrap();
        let ws_url = format!("ws://{}/__mdview_live", handle.addr());
        let (mut socket, _) = tokio_tungstenite::connect_async(&ws_url).await.unwrap();

        let _full = tokio::time::timeout(Duration::from_secs(2), socket.next())
            .await
            .expect("initial WebSocket receive timed out")
            .expect("stream closed")
            .expect("WebSocket receive failed");

        handle.updater().push_theme("body{color:#000}".into()).await;

        let message = tokio::time::timeout(Duration::from_secs(2), socket.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let text = match message {
            Message::Text(t) => t.to_string(),
            other => panic!("expected text, got {other:?}"),
        };

        let event: LiveEvent = serde_json::from_str(&text).unwrap();
        match event {
            LiveEvent::Theme { css } => assert!(css.contains("#000")),
            other => panic!("expected theme, got {other:?}"),
        }
        socket
            .send(Message::Close(None))
            .await
            .expect("close WebSocket");
        drop(socket);
        handle.shutdown().await.unwrap();
    })
    .await;
}
