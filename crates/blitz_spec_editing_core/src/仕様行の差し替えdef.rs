//! @explain バリアントの行を差し替え、そのバリアントの自動 ID を保存順に振り直す。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use serde::Deserialize;

use crate::仕様データ;

/// @explain 仕様行の差し替えとは、1つのバリアントの連続した行を消し、その位置へ新しい行を挿入する変更である。
/// 開始を末尾にし、削除数を0にすれば追記になる。自動 ID は挿入した行も含めて保存順から決まる。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct 仕様行の差し替え {
    シート位置: usize,
    バリアント位置: usize,
    開始: usize,
    削除数: usize,
    挿入: Vec<BTreeMap<String, String>>,
}

impl M不変Data for 仕様行の差し替え {}
impl MValueObject for 仕様行の差し替え {}

impl 仕様行の差し替え {
    pub(crate) fn try_apply(&self, ファイル: &仕様データ) -> Option<仕様データ> {
        let mut シートlist = ファイル.シートlist().to_vec();
        シートlist.get_mut(self.シート位置)?.try_バリアントの行を差し替える(self)?;
        Some(仕様データ::new(シートlist))
    }

    pub(crate) fn バリアント位置(&self) -> usize {
        self.バリアント位置
    }

    pub(crate) fn try_行を差し替える(&self, 行: &mut Vec<BTreeMap<String, String>>) -> Option<()> {
        let 終わり = self.開始.checked_add(self.削除数)?;
        行.get(self.開始..終わり)?;
        行.splice(self.開始..終わり, self.挿入.iter().cloned());
        Some(())
    }
}
