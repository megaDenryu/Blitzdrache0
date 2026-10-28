//! 仕様シート: 1つの判別共用体に対応する仕様の1枚。保存の形の配列の要素である。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::仕様バリアントdef::仕様バリアント;
use crate::値オブジェクト定義def::値オブジェクト定義;

/// 仕様シートとは、1つの判別共用体に対応する仕様の1枚の、識別子とシート名と共用体名と説明と値オブジェクトと、バリアントのことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 仕様シート {
    #[serde(rename = "id")]
    識別子: String,
    #[serde(rename = "name")]
    シート名: String,
    #[serde(rename = "unionName")]
    共用体名: String,
    #[serde(rename = "description")]
    説明: String,
    #[serde(rename = "valueObjects")]
    値オブジェクトlist: Vec<値オブジェクト定義>,
    #[serde(rename = "variants")]
    バリアントlist: Vec<仕様バリアント>,
}

impl M不変Data for 仕様シート {}
impl MValueObject for 仕様シート {}

impl 仕様シート {
    /// 全ての欄を名前付きで受け取り、1枚のシートを作る。
    pub fn from全ての欄(欄: crate::仕様シートの欄Parameter) -> Self {
        let crate::仕様シートの欄Parameter {
            識別子,
            シート名,
            共用体名,
            説明,
            値オブジェクトlist,
            バリアントlist,
        } = 欄;
        Self {
            識別子,
            シート名,
            共用体名,
            説明,
            値オブジェクトlist,
            バリアントlist,
        }
    }

    /// 新しい編集ファイルが持つ、最初の1枚。識別子は `sheet_1`、名前は `新規仕様 1`、共用体名は `NewSpec1` であり、説明は空、最初のバリアントを1つだけ持つ。
    pub(crate) fn 最初の1枚() -> Self {
        Self::from全ての欄(crate::仕様シートの欄Parameter {
            識別子: "sheet_1".to_owned(),
            シート名: "新規仕様 1".to_owned(),
            共用体名: "NewSpec1".to_owned(),
            説明: String::new(),
            値オブジェクトlist: Vec::new(),
            バリアントlist: vec![仕様バリアント::最初のバリアント()],
        })
    }

    /// シートの識別子。
    pub fn 識別子(&self) -> &str {
        &self.識別子
    }

    /// シート名。
    pub fn シート名(&self) -> &str {
        &self.シート名
    }

    /// 共用体名。
    pub fn 共用体名(&self) -> &str {
        &self.共用体名
    }

    /// シートの説明。
    pub fn 説明(&self) -> &str {
        &self.説明
    }

    /// 値オブジェクトの並び。
    pub fn 値オブジェクトlist(&self) -> &[値オブジェクト定義] {
        &self.値オブジェクトlist
    }

    /// バリアントの並び。
    pub fn バリアントlist(&self) -> &[仕様バリアント] {
        &self.バリアントlist
    }
}
