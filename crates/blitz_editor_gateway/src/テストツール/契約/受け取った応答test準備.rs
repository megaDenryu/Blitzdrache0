//! 受け取った応答の準備。手書きの要求が受けた HTTP の応答の状態の番号を読み、続けて本文を JSON として読むか、WebSocket の変更の通知の読み手になる。
#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;

use super::変更の通知の読み手test準備::変更の通知の読み手;

/// 受け取った応答。状態の番号と、状態行より後を読む読み手を持つ。
pub(crate) struct 受け取った応答 {
    状態の番号: u16,
    読み手: BufReader<TcpStream>,
}

impl 受け取った応答 {
    /// 状態行を読み、状態の番号を取り出す。
    pub(crate) fn from状態行まで読んだ接続(mut 読み手: BufReader<TcpStream>) -> Self {
        let mut 状態行 = String::new();
        読み手.read_line(&mut 状態行).unwrap();
        let 状態の番号 = 状態行.split_whitespace().nth(1).unwrap().parse::<u16>().unwrap();
        Self { 状態の番号, 読み手 }
    }

    pub(crate) fn 状態の番号(&self) -> u16 {
        self.状態の番号
    }

    /// ヘッダーを読み飛ばし、サーバーが接続を閉じるまでの本文を JSON として読む。JSON でない本文は文字列の値に、空の本文は null にする。
    pub(crate) fn into本文のjson(mut self) -> serde_json::Value {
        self.ヘッダーを読み飛ばす();
        let mut 本文 = String::new();
        self.読み手.read_to_string(&mut 本文).unwrap();
        if 本文.is_empty() {
            return serde_json::Value::Null;
        }
        serde_json::from_str(&本文).unwrap_or(serde_json::Value::String(本文))
    }

    /// ヘッダーを読み飛ばし、WebSocket の枠を読む変更の通知の読み手になる。
    pub(crate) fn into変更の通知の読み手(mut self) -> 変更の通知の読み手 {
        self.ヘッダーを読み飛ばす();
        変更の通知の読み手::new(self.読み手)
    }

    fn ヘッダーを読み飛ばす(&mut self) {
        loop {
            let mut 行 = String::new();
            self.読み手.read_line(&mut 行).unwrap();
            if 行 == "\r\n" || 行.is_empty() {
                break;
            }
        }
    }
}
