//! 仕様シート: 1つの判別共用体に対応する仕様の1枚。保存の形の配列の要素である。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::仕様バリアントdef::仕様バリアント;
use crate::値オブジェクト定義def::値オブジェクト定義;
use crate::{仕様シートの共用体名, 仕様シートの説明, 仕様シートの識別子, 仕様シート名, 仕様行の差し替え};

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
    /// 全ての欄を受け取り、1枚のシートを作る。欄を足すと引数が増え、作る側がコンパイルで止まる。
    pub fn new(
        識別子: 仕様シートの識別子, シート名: 仕様シート名, 共用体名: 仕様シートの共用体名, 説明: 仕様シートの説明, 値オブジェクトlist: Vec<値オブジェクト定義>, バリアントlist: Vec<仕様バリアント>
    ) -> Self {
        Self {
            識別子: 識別子.into文字列(),
            シート名: シート名.into文字列(),
            共用体名: 共用体名.into文字列(),
            説明: 説明.into文字列(),
            値オブジェクトlist,
            バリアントlist,
        }
    }

    /// 新しい編集ファイルが持つ、最初の1枚。識別子は `sheet_1`、名前は `新規仕様 1`、共用体名は `NewSpec1` であり、説明は空、最初のバリアントを1つだけ持つ。
    pub(crate) fn 最初の1枚() -> Self {
        Self::new(
            仕様シートの識別子::new("sheet_1".to_owned()),
            仕様シート名::new("新規仕様 1".to_owned()),
            仕様シートの共用体名::new("NewSpec1".to_owned()),
            仕様シートの説明::new(String::new()),
            Vec::new(),
            vec![仕様バリアント::最初のバリアント()],
        )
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

    /// 値オブジェクトの List。
    pub fn 値オブジェクトlist(&self) -> &[値オブジェクト定義] {
        &self.値オブジェクトlist
    }

    pub(crate) fn try_バリアントの行を差し替える(&mut self, 差し替え: &仕様行の差し替え) -> Option<()> {
        self.バリアントlist.get_mut(差し替え.バリアント位置())?.try_行を差し替える(差し替え)
    }

    /// バリアントの List。
    pub fn バリアントlist(&self) -> &[仕様バリアント] {
        &self.バリアントlist
    }
}
