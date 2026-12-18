//! @explain 一覧に載せた人物の表示用の素データ: 人物の一覧の1件の通信の形。

use blitz_person_editing_core::一覧に載せた人物;
use serde::Serialize;

/// @explain 一覧に載せた人物の表示用の素データとは、ブラウザへ送る、人物定義のファイル1つの人物の識別子と名前と、プロジェクトフォルダーからの相対パス(斜線で区切った表記)のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 一覧に載せた人物の表示用の素データ {
    識別子: String,
    名前: String,
    ファイル: String,
}

impl 一覧に載せた人物の表示用の素データ {
    pub(crate) fn from一覧に載せた人物(人物: &一覧に載せた人物) -> Self {
        Self {
            識別子: 人物.識別子().文字列().to_string(),
            名前: 人物.名前().文字列().to_string(),
            ファイル: 人物.ファイル().to斜線で区切った表記(),
        }
    }
}
