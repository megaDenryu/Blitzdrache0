//! テスト用の利用者の準備。ブラウザの代わりに、Origin を付けずに Host だけを付けた要求で、ゲートウェイの入口を JSON で読み書きし、変更の通知の WebSocket へつなぐ。
#![allow(clippy::unwrap_used)]

use std::net::SocketAddr;

use super::変更の通知の読み手test準備::変更の通知の読み手;
use super::手書きの要求test準備::{手書きの要求, 要求の方法, 要求の種類};

/// テスト用の利用者。ゲートウェイの接続先を持つ。
pub(crate) struct テスト用の利用者 {
    接続先: SocketAddr,
}

/// JSON の応答。状態の番号と、JSON として読んだ本文の組。
pub(crate) struct 本文をjsonで読んだ応答 {
    状態の番号: u16,
    本文: serde_json::Value,
}

impl 本文をjsonで読んだ応答 {
    pub(crate) fn 状態の番号(&self) -> u16 {
        self.状態の番号
    }

    pub(crate) fn 本文(&self) -> &serde_json::Value {
        &self.本文
    }
}

impl テスト用の利用者 {
    pub(crate) fn new(接続先: SocketAddr) -> Self {
        Self { 接続先 }
    }

    /// GET の入口を読む。
    pub(crate) fn 読む(&self, 経路: &str) -> 本文をjsonで読んだ応答 {
        self.送る(self.要求(要求の種類::ふつうの要求, 経路))
    }

    /// POST の入口へ JSON の本文を送る。
    pub(crate) fn 書く(&self, 経路: &str, 本文: &serde_json::Value) -> 本文をjsonで読んだ応答 {
        self.本文の文字列を書く(経路, &本文.to_string())
    }

    /// POST の入口へ、本文の文字列をそのまま送る。JSON として読めない本文を送るときに使う。
    pub(crate) fn 本文の文字列を書く(&self, 経路: &str, 本文: &str) -> 本文をjsonで読んだ応答 {
        self.送る(self.要求(要求の種類::ふつうの要求, 経路).with方法(要求の方法::Post).with本文(Some(本文.to_string())))
    }

    /// 変更の通知の WebSocket へつなぐ。切り替えに失敗したら落とす。
    pub(crate) fn 変更の通知へつなぐ(&self) -> 変更の通知の読み手 {
        let 応答 = self.要求(要求の種類::WebSocketの接続, "/api/変更の通知").送る(self.接続先);
        assert_eq!(応答.状態の番号(), 101, "WebSocket へ切り替わらなかった");
        応答.into変更の通知の読み手()
    }

    fn 要求(&self, 種類: 要求の種類, 経路: &str) -> 手書きの要求 {
        手書きの要求::new(種類, 経路).withホスト(Some(self.接続先.to_string()))
    }

    fn 送る(&self, 要求: 手書きの要求) -> 本文をjsonで読んだ応答 {
        let 応答 = 要求.送る(self.接続先);
        let 状態の番号 = 応答.状態の番号();
        本文をjsonで読んだ応答 {
            状態の番号, 本文: 応答.into本文のjson()
        }
    }
}
