//! 仕様バリアント: 判別共用体の選択肢1つ分。保存の形の `variants` の配列の要素である。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::仕様カラムdef::仕様カラム;
use crate::仕様行の差し替え;

/// 仕様バリアントとは、判別共用体の選択肢1つ分の、タグと列と行のことである。行は列のキーから文字列の値への対応であり、行は識別子を持たない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 仕様バリアント {
    #[serde(rename = "tag")]
    タグ: String,
    #[serde(rename = "columns")]
    カラムlist: Vec<仕様カラム>,
    #[serde(rename = "rows")]
    行list: Vec<BTreeMap<String, String>>,
}

impl M不変Data for 仕様バリアント {}
impl MValueObject for 仕様バリアント {}

impl 仕様バリアント {
    /// タグと列と行から作る。
    pub fn new(タグ: String, カラムlist: Vec<仕様カラム>, 行list: Vec<BTreeMap<String, String>>) -> Self {
        Self { タグ, カラムlist, 行list }
    }

    /// 新しい仕様シートの最初のバリアント。タグは `DefaultVariant` であり、自動採番の `id` の列を1つ持ち、行は無い。
    pub(crate) fn 最初のバリアント() -> Self {
        Self::new("DefaultVariant".to_owned(), vec![仕様カラム::自動採番のid列()], Vec::new())
    }

    pub(crate) fn try_行を差し替える(&mut self, 差し替え: &仕様行の差し替え) -> Option<()> {
        差し替え.try_行を差し替える(&mut self.行list)?;
        for カラム in self.カラムlist.iter().filter(|カラム| カラム.型の名前() == "autoid") {
            let 接頭辞 = カラム.接頭辞().filter(|接頭辞| !接頭辞.is_empty()).unwrap_or("No.");
            for (位置, 行) in self.行list.iter_mut().enumerate() {
                行.insert(カラム.キー().to_owned(), format!("{接頭辞}{:03}", 位置 + 1));
            }
        }
        Some(())
    }

    /// 選択肢のタグ。
    pub fn タグ(&self) -> &str {
        &self.タグ
    }

    /// 列の List。
    pub fn カラムlist(&self) -> &[仕様カラム] {
        &self.カラムlist
    }

    /// 行の List。
    pub fn 行list(&self) -> &[BTreeMap<String, String>] {
        &self.行list
    }
}
