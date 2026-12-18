//! @explain @external 手書きの HTTP の利用者: 標準ライブラリの TcpStream へ HTTP の要求(Host を付けた GET と POST・JSON の本文)を手で書いて送り、状態の番号と本文を読む。
//! 要求ごとに接続を作り、`Connection: close` で応答の終わりまで読む。経路の日本語は大文字のパーセント符号にする(ブラウザと同じ)。

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use super::確認の失敗def::確認の失敗;

/// @purpose 応答を待つ上限。エディターは画面なしで要求を数ミリ秒で返すため、これを超えたら止まっているとみなす。
const 応答を待つ時間: Duration = Duration::from_secs(10);

/// @explain 受け取った応答とは、HTTP の応答の状態の番号と本文のことである。
pub(super) struct 受け取った応答 {
    状態の番号: u16,
    本文: String,
}

impl 受け取った応答 {
    pub(super) fn 本文(&self) -> &str {
        &self.本文
    }

    /// @explain 状態の番号が 200 なら応答をそのまま返し、そうでなければ何をしたかと本文を添えて失敗にする。
    pub(super) fn check成功(self, 何をしたか: &str) -> Result<Self, 確認の失敗> {
        self.check状態の番号(200, 何をしたか)
    }

    /// @explain 状態の番号が期待どおりなら応答をそのまま返し、そうでなければ何をしたかと本文を添えて失敗にする。断られることを確かめる筋書きが使う。
    pub(super) fn check状態の番号(self, 期待: u16, 何をしたか: &str) -> Result<Self, 確認の失敗> {
        if self.状態の番号 == 期待 {
            return Ok(self);
        }
        Err(確認の失敗::応答が想定と違う(format!("{何をしたか}が状態の番号 {} を返した(期待は {期待}。本文: {})", self.状態の番号, self.本文)))
    }

    /// @explain 本文に断片が含まれることを確かめる。含まれなければ、確かめたことと本文を添えて失敗にする。
    pub(super) fn check本文に含まれる(&self, 断片: &str, 確かめたこと: &str) -> Result<(), 確認の失敗> {
        if self.本文.contains(断片) {
            return Ok(());
        }
        Err(確認の失敗::応答が想定と違う(format!("「{確かめたこと}」が成り立たない。本文に {断片} が無い(本文: {})", self.本文)))
    }
}

/// @explain 手書きの HTTP の利用者とは、1つの接続先へ要求を送る利用者のことである。
pub(super) struct 手書きのhttpの送り手 {
    接続先: SocketAddr,
}

impl 手書きのhttpの送り手 {
    pub(super) fn new(接続先: SocketAddr) -> Self {
        Self { 接続先 }
    }

    /// @explain GET で経路を読む。
    pub(super) fn try_読む(&self, 経路: &str) -> io::Result<受け取った応答> {
        self.try_送る("GET", 経路, None)
    }

    /// @explain POST で JSON の本文を書く。
    pub(super) fn try_書く(&self, 経路: &str, 本文: &str) -> io::Result<受け取った応答> {
        self.try_送る("POST", 経路, Some(本文))
    }

    fn try_送る(&self, 方法: &str, 経路: &str, 本文: Option<&str>) -> io::Result<受け取った応答> {
        let mut 接続 = TcpStream::connect(self.接続先)?;
        接続.set_read_timeout(Some(応答を待つ時間))?;
        let mut 行list = vec![format!("{方法} {} HTTP/1.1", 符号化した経路(経路)), format!("Host: {}", self.接続先), "Connection: close".to_string()];
        if let Some(本文) = 本文 {
            行list.push("Content-Type: application/json".to_string());
            行list.push(format!("Content-Length: {}", 本文.len()));
        }
        // @external @explain ヘッダーの後の空の行で区切り、本文を続ける。HTTP の行の区切りは CR と LF の2バイトである。
        let mut 文面: String = 行list.into_iter().map(|行| 行 + "\r\n").collect();
        文面.push_str("\r\n");
        文面.push_str(本文.unwrap_or(""));
        接続.write_all(文面.as_bytes())?;
        let mut 応答 = Vec::new();
        接続.read_to_end(&mut 応答)?;
        読み取った応答(&String::from_utf8_lossy(&応答))
    }
}

// @explain 状態行の2つ目の語を状態の番号とし、ヘッダーの後の空の行より後ろを本文とする。
fn 読み取った応答(文面: &str) -> io::Result<受け取った応答> {
    let 壊れている = || io::Error::new(io::ErrorKind::InvalidData, format!("HTTP の応答として読めない: {文面}"));
    let (ヘッダー, 本文) = 文面.split_once("\r\n\r\n").ok_or_else(壊れている)?;
    let 状態の番号 = ヘッダー.lines().next().and_then(|状態行| 状態行.split_whitespace().nth(1)).and_then(|語| 語.parse::<u16>().ok()).ok_or_else(壊れている)?;
    Ok(受け取った応答 { 状態の番号, 本文: 本文.to_string() })
}

// @explain 経路の ASCII でないバイトを、大文字のパーセント符号にする。ASCII の文字はそのまま書く。
fn 符号化した経路(経路: &str) -> String {
    経路.bytes().map(|バイト| if バイト.is_ascii() { char::from(バイト).to_string() } else { format!("%{バイト:02X}") }).collect()
}
