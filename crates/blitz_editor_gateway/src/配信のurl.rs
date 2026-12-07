//! 配信の URL。ブラウザが開く、待ち受けている IP アドレスと番号。

use std::fmt;
use std::net::{IpAddr, SocketAddr};

use crate::ポート番号;

/// 配信の URL とは、ブラウザが開く、待ち受けている IP アドレスとポート番号のことである。PC の名前は使わない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 配信のURL {
    ipアドレス: IpAddr,
    ポート番号: ポート番号,
}

impl 配信のURL {
    pub(crate) fn new(ipアドレス: IpAddr, ポート番号: ポート番号) -> Self {
        Self { ipアドレス, ポート番号 }
    }

    /// ポート番号。
    pub fn ポート番号(&self) -> ポート番号 {
        self.ポート番号
    }

    /// 標準ライブラリの接続の関数へ渡すソケットアドレス。
    pub fn 外部の道具へ渡すソケットアドレス(&self) -> SocketAddr {
        SocketAddr::new(self.ipアドレス, self.ポート番号.番号())
    }
}

impl fmt::Display for 配信のURL {
    // 参照: SocketAddr の表記は IPv6 を角括弧で囲む。
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "http://{}/", self.外部の道具へ渡すソケットアドレス())
    }
}
