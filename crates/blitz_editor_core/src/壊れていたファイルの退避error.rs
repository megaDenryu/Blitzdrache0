//! @explain @contract @see 内容が壊れていて読めなかったファイルを、書き直す前に退避先へコピーできなかった理由。
//! 文は、ログへそのまま出力する。層3はこの失敗をログへ書かないため、自動で書き戻すファイルが値として持ち、層6の呼び出し側が読んでログへ書く。
//! 参照: `_doc/設計/ファイル形式のバージョンの設計.md`「決まり」の項「読めなかったファイルへ自動で書き戻さない」。

use blitz_design::{MValueObject, M不変Data};
use blitz_file::絶対ファイルパス;

/// @explain 壊れていたファイルの退避Errorとは、内容が壊れていて読めなかったファイルを、書き直す前に退避先へコピーしようとして、入出力に失敗した理由のことである。元のファイルと退避先と、OS が返した失敗の種類と説明を持つ。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("壊れていたファイル {元のファイル} を退避先 {退避先} へコピーできなかった: {説明}")]
pub struct 壊れていたファイルの退避Error {
    元のファイル: 絶対ファイルパス,
    退避先: 絶対ファイルパス,
    種類: std::io::ErrorKind,
    説明: String,
}

impl M不変Data for 壊れていたファイルの退避Error {}
impl MValueObject for 壊れていたファイルの退避Error {}

impl 壊れていたファイルの退避Error {
    pub(crate) fn from元のファイルと退避先と入出力の失敗(元のファイル: 絶対ファイルパス, 退避先: 絶対ファイルパス, 入出力の失敗: &std::io::Error) -> Self {
        Self {
            元のファイル,
            退避先,
            種類: 入出力の失敗.kind(),
            説明: 入出力の失敗.to_string(),
        }
    }

    pub fn 元のファイル(&self) -> &絶対ファイルパス {
        &self.元のファイル
    }

    pub fn 退避先(&self) -> &絶対ファイルパス {
        &self.退避先
    }

    pub fn 種類(&self) -> std::io::ErrorKind {
        self.種類
    }
}
