//! @explain 知らない区切りの表示用の素データ: 人物定義の最上位に書かれていた、定義していない区切り1つの通信の形。

use blitz_person_editing_core::知らない区切り;
use serde::Serialize;

/// @explain @contract 知らない区切りの表示用の素データとは、ブラウザへ送る、定義していない区切り(`見た目` など)の名前と、ファイルに書かれていた中身の JSON の文字のことである。画面は中身を読めるだけで、書き換えない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 知らない区切りの表示用の素データ {
    名前: String,
    書かれた文字: String,
}

impl 知らない区切りの表示用の素データ {
    pub(crate) fn from知らない区切り(区切り: &知らない区切り) -> Self {
        Self {
            名前: 区切り.名前().to_string(),
            書かれた文字: 区切り.書かれた文字().to_string(),
        }
    }
}
