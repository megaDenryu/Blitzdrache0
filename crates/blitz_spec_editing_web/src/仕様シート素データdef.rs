//! 仕様シート素データ: 1つの判別共用体に対応する仕様の1枚の通信の形。道具のコアの `仕様シート` と、型付きで相互に写す。

use blitz_spec_editing_core::{仕様シート, 仕様シートの共用体名, 仕様シートの識別子, 仕様シートの説明, 仕様シート名};
use serde::{Deserialize, Serialize};

use crate::仕様バリアント素データdef::仕様バリアント素データ;
use crate::値オブジェクト素データdef::値オブジェクト素データ;

/// 仕様シート素データとは、1つの判別共用体に対応する仕様の1枚の、識別子とシート名と共用体名と説明と値オブジェクトと、バリアントの通信の形のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 仕様シート素データ {
    #[serde(rename = "id")]
    識別子: String,
    #[serde(rename = "name")]
    シート名: String,
    #[serde(rename = "unionName")]
    共用体名: String,
    #[serde(rename = "description")]
    説明: String,
    #[serde(rename = "valueObjects")]
    値オブジェクトlist: Vec<値オブジェクト素データ>,
    #[serde(rename = "variants")]
    バリアントlist: Vec<仕様バリアント素データ>,
}

impl 仕様シート素データ {
    pub(crate) fn from仕様シート(シート: &仕様シート) -> Self {
        Self {
            識別子: シート.識別子().to_owned(),
            シート名: シート.シート名().to_owned(),
            共用体名: シート.共用体名().to_owned(),
            説明: シート.説明().to_owned(),
            値オブジェクトlist: シート.値オブジェクトlist().iter().map(値オブジェクト素データ::from値オブジェクト定義).collect(),
            バリアントlist: シート.バリアントlist().iter().map(仕様バリアント素データ::from仕様バリアント).collect(),
        }
    }

    // 欄を全部取り出して作る。素データの欄が増えると、ここで取り出しが足りずコンパイルが止まる。コアの欄が増えると、コアの `new` の引数が増えて止まる。
    pub(crate) fn into仕様シート(self) -> 仕様シート {
        let Self {
            識別子,
            シート名,
            共用体名,
            説明,
            値オブジェクトlist,
            バリアントlist,
        } = self;
        仕様シート::new(
            仕様シートの識別子::new(識別子),
            仕様シート名::new(シート名),
            仕様シートの共用体名::new(共用体名),
            仕様シートの説明::new(説明),
            値オブジェクトlist.into_iter().map(値オブジェクト素データ::into値オブジェクト定義).collect(),
            バリアントlist.into_iter().map(仕様バリアント素データ::into仕様バリアント).collect(),
        )
    }
}
