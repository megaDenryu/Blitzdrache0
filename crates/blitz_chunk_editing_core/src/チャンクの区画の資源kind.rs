//! @explain @contract チャンクの区画の資源Kind: 1つのチャンクの区画の内容のうち、書き換えた資源の区別。チャンク編集の変更の範囲の `チャンクの区画` が持ち、ほかの資源を持てないことを型で守る。

use blitz_design::{MValueObject, M不変Data};

use crate::書き換えた資源Kind;

/// @explain チャンクの区画の資源Kindとは、1つのチャンクの区画の内容のうち、散布の設定と見下ろし図の下書きのどちらを書き換えたかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum チャンクの区画の資源Kind {
    散布,
    見下ろし図の下書き,
}

impl M不変Data for チャンクの区画の資源Kind {}
impl MValueObject for チャンクの区画の資源Kind {}

impl チャンクの区画の資源Kind {
    pub fn to書き換えた資源kind(self) -> 書き換えた資源Kind {
        match self {
            Self::散布 => 書き換えた資源Kind::散布,
            Self::見下ろし図の下書き => 書き換えた資源Kind::見下ろし図の下書き,
        }
    }
}
