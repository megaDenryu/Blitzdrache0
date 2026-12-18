//! @explain 仕様カラム素データ: 仕様バリアントが持つ列1本分の通信の形。道具のコアの `仕様カラム` と、型付きで相互に写す。

use blitz_spec_editing_core::{仕様カラム, 仕様カラムのキー, 仕様カラムの型の名前, 仕様カラムの接頭辞};
use serde::{Deserialize, Serialize};

/// @explain 仕様カラム素データとは、仕様バリアントが持つ列1本分の、キーと型の名前と接頭辞と列挙の選択肢の通信の形のことである。
/// 型の名前は、組み込みの型の名前か、同じシートが定義する値オブジェクトの名前のどちらかである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 仕様カラム素データ {
    #[serde(rename = "key")]
    キー: String,
    #[serde(rename = "type")]
    型の名前: String,
    #[serde(rename = "prefix", default, skip_serializing_if = "Option::is_none")]
    接頭辞: Option<String>,
    #[serde(rename = "options", default, skip_serializing_if = "Option::is_none")]
    列挙の選択肢: Option<Vec<String>>,
}

impl 仕様カラム素データ {
    pub(crate) fn from仕様カラム(カラム: &仕様カラム) -> Self {
        Self {
            キー: カラム.キー().to_owned(),
            型の名前: カラム.型の名前().to_owned(),
            接頭辞: カラム.接頭辞().map(str::to_owned),
            列挙の選択肢: カラム.列挙の選択肢().map(<[String]>::to_vec),
        }
    }

    // @purpose 欄を全部取り出して作る。素データの欄が増えると、ここで取り出しが足りずコンパイルが止まる。コアの欄が増えると、コアの `new` の引数が増えて止まる。
    pub(crate) fn into仕様カラム(self) -> 仕様カラム {
        let Self {
            キー, 型の名前, 接頭辞, 列挙の選択肢
        } = self;
        仕様カラム::new(仕様カラムのキー::new(キー), 仕様カラムの型の名前::new(型の名前), 接頭辞.map(仕様カラムの接頭辞::new), 列挙の選択肢)
    }
}
