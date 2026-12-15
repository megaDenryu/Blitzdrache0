//! 誤りを画面の理由にするの、`blitz_chunk_editing_view` の誤りの型の読み替え。チャンク編集のパネルが求めた操作を世界のファイルのコマンドにできない理由を、利用者が次にする手を決められる文にする。細かい違いは詳しい内容(ログとコピー)に残す。

use blitz_chunk_editing_view::{チャンク編集のパネルが求める操作の変換Error, 世界の木へ置く位置の計算Error};
use blitz_editor_view::{画面の文, 画面の理由};

use super::誤りを画面の理由にする;

impl 誤りを画面の理由にする for チャンク編集のパネルが求める操作の変換Error {
    fn to画面の理由(&self) -> 画面の理由 {
        match self {
            Self::配置情報の欄の変更(理由) => 理由.to画面の理由().with詳しい内容(self.to_string()),
            Self::建物と散布の操作(理由) | Self::動物の操作(理由) => 理由.to画面の理由().with詳しい内容(self.to_string()),
            Self::世界の木へ置く位置(理由) => 理由.to画面の理由().with詳しい内容(self.to_string()),
        }
    }
}

impl 誤りを画面の理由にする for 世界の木へ置く位置の計算Error {
    fn to画面の理由(&self) -> 画面の理由 {
        画面の理由::new(画面の文::from定数("置く位置に地面が無いか、編集中のチャンクの外です。"))
            .with次にすること(画面の文::from定数("地面の上の、編集中のチャンクの中へ置いてください。"))
            .with詳しい内容(self.to_string())
    }
}
