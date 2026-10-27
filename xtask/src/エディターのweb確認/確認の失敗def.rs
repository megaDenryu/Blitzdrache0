//! 確認の失敗: `editor-web-check` が合格できなかった理由。

use std::fmt;
use std::io;
use std::process::ExitStatus;

/// 確認の失敗とは、`editor-web-check` が、置き場を用意できなかったか、エディターを起こせなかったか、HTTP の読み書きが想定と違ったか、エディターが正しく終わらなかったことである。
#[derive(Debug)]
pub(super) enum 確認の失敗 {
    置き場を空にできない(io::Error),
    cargoを起こせない(io::Error),
    ビルドが失敗した(ExitStatus),
    エディターが配信のURLを出さなかった(String),
    通信できない(io::Error),
    応答が想定と違う(String),
    保存先の名前を読めない,
    保存したファイルを読めない(io::Error),
    エディターが正しく終わらなかった(String),
}

impl fmt::Display for 確認の失敗 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::置き場を空にできない(理由) => write!(書き先, "プロジェクト置き場を空にできなかった: {理由}"),
            Self::cargoを起こせない(理由) => write!(書き先, "cargo を起こせなかった: {理由}"),
            Self::ビルドが失敗した(状態) => write!(書き先, "エディターのビルドが失敗した({状態})"),
            Self::エディターが配信のURLを出さなかった(理由) => write!(書き先, "エディターが配信の URL の行を出さなかった: {理由}"),
            Self::通信できない(理由) => write!(書き先, "エディターと HTTP で通信できなかった: {理由}"),
            Self::応答が想定と違う(説明) => write!(書き先, "応答が想定と違う: {説明}"),
            Self::保存先の名前を読めない => write!(書き先, "保存したはずのファイルの名前を文字列として読めなかった"),
            Self::保存したファイルを読めない(理由) => write!(書き先, "保存したはずのファイルを読めなかった: {理由}"),
            Self::エディターが正しく終わらなかった(説明) => write!(書き先, "エディターが正しく終わらなかった: {説明}"),
        }
    }
}
