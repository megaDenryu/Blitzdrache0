//! 誤りを画面の理由にするの、`blitz_form_version_json`の誤りの型の読み替え。`JSONのparseError` の `Display` は日本語だが、行と位置を含むので詳しい内容に残し、画面には書き方の誤りと確かめる手を出す。

use blitz_editor_view::{画面の文, 画面の理由};
use blitz_form_version_json::JSONのparseError;

use super::誤りを画面の理由にする;

impl 誤りを画面の理由にする for JSONのparseError {
    fn to画面の理由(&self) -> 画面の理由 {
        画面の理由::new(画面の文::from定数("ファイルの内容が正しい形で書かれていません。"))
            .with次にすること(画面の文::from定数("ファイルが壊れていないか確かめてください。バックアップがあれば、そのファイルを使ってください。"))
            .with詳しい内容(self.to_string())
    }
}
