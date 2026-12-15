//! 誤りを画面の理由にするの、編集できるファイル(`編集できるファイル`)の `コマンドの確認Error` の読み替え。ファイルを映すパネルが映す種類(プレハブ・骨格のファイル・タイムライン)のコマンドを断られた理由を、お知らせ欄へ出す形にする。
//! プレハブと骨格のファイルの理由は、`blitz_model_editing_view` の読み替えが持つ。このクレートのトレイトで同じ理由を答えるために、それへ渡す。

use blitz_editor_view::{画面の文, 画面の理由};
use blitz_model_editing_core::骨格のファイルのコマンドの確認Error;
use blitz_model_editing_view::誤りを画面の理由にする as 層5の読み替え;
use blitz_prefab_editing_core::プレハブのコマンドの確認Error;
use blitz_timeline_editing_core::タイムラインのコマンドの確認Error;

use super::誤りを画面の理由にする;

impl 誤りを画面の理由にする for プレハブのコマンドの確認Error {
    fn to画面の理由(&self) -> 画面の理由 {
        層5の読み替え::to画面の理由(self)
    }
}

impl 誤りを画面の理由にする for 骨格のファイルのコマンドの確認Error {
    fn to画面の理由(&self) -> 画面の理由 {
        層5の読み替え::to画面の理由(self)
    }
}

impl 誤りを画面の理由にする for タイムラインのコマンドの確認Error {
    fn to画面の理由(&self) -> 画面の理由 {
        画面の理由::new(画面の文::from定数("その操作は、今のタイムラインの状態では行えません。"))
            .with次にすること(画面の文::from定数("トラックとクリップの位置や範囲を確かめてから、もう一度操作してください。"))
            .with詳しい内容(self.to_string())
    }
}
