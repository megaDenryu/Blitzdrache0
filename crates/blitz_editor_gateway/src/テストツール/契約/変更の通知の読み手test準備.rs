//! 変更の通知の読み手の準備。WebSocket へ切り替わった接続から、サーバーが送る枠(マスクしない文の枠)を1つずつ読み、変更の通知の JSON にする。
#![allow(clippy::unwrap_used)]

use std::io::{BufReader, Read};
use std::net::TcpStream;

// WebSocket の枠の種類のうち、接続を閉じる枠の番号(RFC 6455 の 5.2 の opcode)。
const 閉じる枠の種類: u8 = 0x8;

/// 変更の通知の読み手。サーバーが接続を閉じたか、読む時間を過ぎたら、それ以上は読まない。
pub(crate) struct 変更の通知の読み手 {
    読み手: BufReader<TcpStream>,
}

impl 変更の通知の読み手 {
    pub(crate) fn new(読み手: BufReader<TcpStream>) -> Self {
        Self { 読み手 }
    }

    /// 次の通知を読む。接続が切れていれば落とす。
    pub(crate) fn 次の通知(&mut self) -> serde_json::Value {
        let 文 = self.次の枠の文().unwrap();
        serde_json::from_str(&文).unwrap()
    }

    /// 次の枠を読もうとして、接続が切れていたか(閉じる枠・接続の終わり・読む時間を過ぎた)を答える。
    pub(crate) fn 切れたか(&mut self) -> bool {
        self.次の枠の文().is_none()
    }

    // 枠の長さは、7ビットの値か、126 なら続く2バイト、127 なら続く8バイトである(RFC 6455 の 5.2)。
    fn 次の枠の文(&mut self) -> Option<String> {
        let mut 先頭 = [0u8; 2];
        self.読み手.read_exact(&mut 先頭).ok()?;
        let 長さ = match 先頭[1] & 0x7f {
            126 => {
                let mut 続き = [0u8; 2];
                self.読み手.read_exact(&mut 続き).ok()?;
                usize::from(u16::from_be_bytes(続き))
            }
            127 => {
                let mut 続き = [0u8; 8];
                self.読み手.read_exact(&mut 続き).ok()?;
                usize::try_from(u64::from_be_bytes(続き)).unwrap()
            }
            短い長さ => usize::from(短い長さ),
        };
        let mut 本文 = vec![0u8; 長さ];
        self.読み手.read_exact(&mut 本文).ok()?;
        if 先頭[0] & 0x0f == 閉じる枠の種類 {
            return None;
        }
        Some(String::from_utf8(本文).unwrap())
    }
}
