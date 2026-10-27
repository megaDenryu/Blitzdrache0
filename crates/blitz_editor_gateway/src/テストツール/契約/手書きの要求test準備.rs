//! 手書きの要求の準備。Host と Origin を自由に付けるため、標準ライブラリの TcpStream へ HTTP の要求を手で書いて送り、状態の番号と、WebSocket の最初の枠の文を読む。
#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// 手書きの要求の方法。
#[derive(Clone, Copy)]
pub(crate) enum 要求の方法 {
    GET,
    POST,
}

/// 手書きの要求の種類。接続の扱いのヘッダーを決める。
#[derive(Clone, Copy)]
pub(crate) enum 要求の種類 {
    ふつうの要求,
    WebSocketの接続,
}

/// 手書きの要求。方法(既定は GET)・経路・種類・本文・Host・Origin を持ち、ヘッダーは付けるものだけを書く。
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
            方法: 要求の方法::GET,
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
        let mut 文面 = format!("GET {} HTTP/1.1\r\n", self.経路);
        if let Some(ホスト) = &self.ホスト {
            文面.push_str(&format!("Host: {ホスト}\r\n"));
        }
        if let Some(オリジン) = &self.オリジン {
            文面.push_str(&format!("Origin: {オリジン}\r\n"));
        }
        match self.種類 {
            要求の種類::ふつうの要求 => 文面.push_str("Connection: close\r\n"),
            要求の種類::WebSocketの接続 => 文面.push_str("Connection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n"),
        }
        文面.push_str("\r\n");
        文面
    }

    /// 接続先へ送り、状態行まで読んだ応答を返す。
    pub(crate) fn 送る(&self, 接続先: SocketAddr) -> 受け取った応答 {
        let mut 接続 = TcpStream::connect(接続先).unwrap();
        接続.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        接続.write_all(self.文面().as_bytes()).unwrap();
        let mut 読み手 = BufReader::new(接続);
        let mut 状態行 = String::new();
        読み手.read_line(&mut 状態行).unwrap();
        let 状態の番号 = 状態行.split_whitespace().nth(1).unwrap().parse::<u16>().unwrap();
        受け取った応答 { 状態の番号, 読み手 }
    }
}

/// 受け取った応答。状態の番号と、状態行より後を読む読み手を持つ。
pub(crate) struct 受け取った応答 {
    状態の番号: u16,
    読み手: BufReader<TcpStream>,
}

impl 受け取った応答 {
    pub(crate) fn 状態の番号(&self) -> u16 {
        self.状態の番号
    }

    /// ヘッダーを読み飛ばし、サーバーが最初に送った WebSocket の文の枠(125バイト以下)の本文を読む。
    pub(crate) fn into最初の枠の文(mut self) -> String {
        loop {
            let mut 行 = String::new();
            self.読み手.read_line(&mut 行).unwrap();
            if 行 == "\r\n" || 行.is_empty() {
                break;
            }
        }
        let mut 枠の先頭 = [0u8; 2];
        self.読み手.read_exact(&mut 枠の先頭).unwrap();
        let 長さ = usize::from(枠の先頭[1] & 0x7f);
        assert!(長さ < 126, "枠の長さが125バイトを超えた");
        let mut 本文 = vec![0u8; 長さ];
        self.読み手.read_exact(&mut 本文).unwrap();
        String::from_utf8(本文).unwrap()
    }
}
