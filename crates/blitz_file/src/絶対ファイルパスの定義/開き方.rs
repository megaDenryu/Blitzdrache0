//! 開き方: 絶対ファイルパスを、まだ無いときだけ空で作る口と、書き足す形で開いて書き込み先を返す口。
//!
//! 一時ファイル経由の書き込みは書き終えた中身を1度に置き換えるため、長い処理の出力を少しずつ書き足すログには使えない。
//! ログの置き場が同じ秒に始まった別の実行と名前を取り合わないよう、名前を選ぶことと作ることを1つの操作にする口も要る。
//! 2つとも、生のパスを外へ出さずにこの型のメソッドとして持つ。

use std::fs::{File, OpenOptions};

use super::絶対ファイルパス;

impl 絶対ファイルパス {
    /// まだ無いときだけ空のファイルを作る。在れば種類が `AlreadyExists` の入出力の失敗を返し、在る中身を触らない。
    pub fn 無ければ空で作る(&self) -> std::io::Result<()> {
        OpenOptions::new().write(true).create_new(true).open(&self.0).map(|_| ())
    }

    /// 書き足す形で開く。無ければ作り、在る中身を切り詰めない。
    pub fn 書き足す形で開く(&self) -> std::io::Result<File> {
        OpenOptions::new().create(true).append(true).open(&self.0)
    }
}
