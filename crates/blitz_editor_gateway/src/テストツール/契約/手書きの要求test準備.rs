//! @explain @purpose 手書きの要求の準備。Host と Origin を自由に付けるため、標準ライブラリの TcpStream へ HTTP の要求(方法・経路・ヘッダー・JSON の本文)を手で書いて送る。応答は `受け取った応答` が読む。
#![allow(clippy::unwrap_used)]

use std::io::{BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use super::受け取った応答test準備::受け取った応答;

#[derive(Clone, Copy)]
pub(crate) enum 要求の方法 {
    Get,
    Post,
}

/// @explain 手書きの要求の種類。接続の扱いのヘッダーを決める。
#[derive(Clone, Copy)]
pub(crate) enum 要求の種類 {
    ふつうの要求,
    WebSocketの接続,
}

/// @explain 手書きの要求。方法(既定は GET)・経路・種類・本文・Host・Origin を持ち、ヘッダーは付けるものだけを書く。経路は日本語のまま渡してよい。
pub(crate) struct 手書きの要求 {
    方法: 要求の方法,
    種類: 要求の種類,
    経路: String,
    本文: Option<String>,
    ホスト: Option<String>,
    オリジン: Option<String>,
}

impl 手書きの要求 {
    pub(crate) fn new(種類: 要求の種類, 経路: &str) -> Self {
        Self {
            方法: 要求の方法::Get,
            種類,
            経路: 経路.to_string(),
            本文: None,
            ホスト: None,
            オリジン: None,
        }
    }

    pub(crate) fn with方法(mut self, 方法: 要求の方法) -> Self {
        self.方法 = 方法;
        self
    }

    pub(crate) fn with本文(mut self, 本文: Option<String>) -> Self {
        self.本文 = 本文;
        self
    }

    pub(crate) fn withホスト(mut self, ホスト: Option<String>) -> Self {
        self.ホスト = ホスト;
        self
    }

    pub(crate) fn withオリジン(mut self, オリジン: Option<String>) -> Self {
        self.オリジン = オリジン;
        self
    }

    fn 文面(&self) -> String {
        let 方法 = match self.方法 {
            要求の方法::Get => "GET",
            要求の方法::Post => "POST",
        };
        let mut 行list = vec![format!("{方法} {} HTTP/1.1", 符号化した経路(&self.経路))];
        if let Some(ホスト) = &self.ホスト {
            行list.push(format!("Host: {ホスト}"));
        }
        if let Some(オリジン) = &self.オリジン {
            行list.push(format!("Origin: {オリジン}"));
        }
        match self.種類 {
            要求の種類::ふつうの要求 => 行list.push("Connection: close".to_string()),
            要求の種類::WebSocketの接続 => {
                for 行 in ["Connection: Upgrade", "Upgrade: websocket", "Sec-WebSocket-Version: 13", "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ=="] {
                    行list.push(行.to_string());
                }
            }
        }
        if let Some(本文) = &self.本文 {
            行list.push("Content-Type: application/json".to_string());
            行list.push(format!("Content-Length: {}", 本文.len()));
        }
        // @explain @external ヘッダーの後の空の行で区切り、本文を続ける。HTTP の行の区切りは CR と LF の2バイトである。
        let mut 文面: String = 行list.into_iter().map(|行| 行 + "\r\n").collect();
        文面.push_str("\r\n");
        文面.push_str(self.本文.as_deref().unwrap_or(""));
        文面
    }

    /// @explain 接続先へ送り、状態行まで読んだ応答を返す。
    pub(crate) fn 送る(&self, 接続先: SocketAddr) -> 受け取った応答 {
        let mut 接続 = TcpStream::connect(接続先).unwrap();
        接続.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        接続.write_all(self.文面().as_bytes()).unwrap();
        受け取った応答::from状態行まで読んだ接続(BufReader::new(接続))
    }
}

// @explain @external 経路の ASCII でないバイトを、ブラウザと同じく大文字のパーセント符号にする。ASCII の文字(符号化済みの `%` を含む)はそのまま書く。
fn 符号化した経路(経路: &str) -> String {
    経路.bytes().map(|バイト| if バイト.is_ascii() { char::from(バイト).to_string() } else { format!("%{バイト:02X}") }).collect()
}
