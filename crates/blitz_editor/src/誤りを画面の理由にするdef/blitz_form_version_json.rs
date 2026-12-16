//! `blitz_form_version_json`の誤りの型の読み替え。`JSONのparseError` の `Display` は日本語だが、行と位置を含むので詳しい内容に残し、画面には書き方の誤りと確かめる手を出す。

use blitz_editor_view::{画面に出す理由, 画面の案内};
use blitz_form_version_json::JSONのparseError;

use super::エディターの読み替え;

impl 画面に出す理由<エディターの読み替え> for JSONのparseError {
    fn 画面への案内(&self) -> 画面の案内 {
        画面の案内::from定数("ファイルの内容が正しい形で書かれていません。", "ファイルが壊れていないか確認してください。バックアップがあれば、そのファイルを使ってください。")
    }
}
