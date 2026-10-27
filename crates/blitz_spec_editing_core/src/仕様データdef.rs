//! 仕様データ: 仕様編集の編集ファイル。仕様シートの並びを、検証済みの形(欄の有無と種類)で持つ。
//! 層3の `編集できるファイル` と `保存できるファイル` の実装は、トレイトの実装を1トレイトにつき1ファイルに置く規約(`.claude/規約/コード/分割.md` の「切り出しの根拠義務」の条1)に従い、子のファイルへ分ける。
//! 通信との値の受け渡しは、保存の形(版1)と同じ JSON の配列の `serde_json::Value` で行う。Web の道具の通信の変換が素データとの変換にそれを使う。

#[path = "仕様データdef/保存できるファイルの実装.rs"]
mod 保存できるファイルの実装;
#[path = "仕様データdef/編集できるファイルの実装.rs"]
mod 編集できるファイルの実装;

use blitz_design::{MModelState, M不変Data};
use blitz_editor_core::ファイルの拡張子;
use serde_json::Value;

use crate::仕様シートdef::仕様シート;
use crate::仕様データの読み込みerrordef::仕様データの読み込みError;
use crate::保存の形def::仕様データの点を除いた拡張子;

/// 仕様データとは、仕様編集の編集ファイルであり、検証済みの仕様シートの並びのことである。シートの数は0でもよい。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 仕様データ {
    シートlist: Vec<仕様シート>,
}

impl M不変Data for 仕様データ {}
impl MModelState for 仕様データ {}

impl Default for 仕様データ {
    /// 新しい編集ファイルの中身。最初の1枚のシートだけを持つ。
    fn default() -> Self {
        Self {
            シートlist: vec![仕様シート::最初の1枚()],
        }
    }
}

impl 仕様データ {
    /// 仕様データのファイルに付ける拡張子。保存先の一覧と、保存先へ拡張子を補うときに使う。
    pub const 保存先の拡張子: ファイルの拡張子 = ファイルの拡張子::new(仕様データの点を除いた拡張子);

    /// 仕様シートの配列の形の JSON の値から、仕様データを読む。形に合わなければ断る。
    pub fn try_from値(値: Value) -> Result<Self, 仕様データの読み込みError> {
        let シートlist = serde_json::from_value::<Vec<仕様シート>>(値).map_err(|理由| 仕様データの読み込みError::形に合わない { 説明: 理由.to_string() })?;
        Ok(Self { シートlist })
    }

    /// 仕様シートの配列の形の JSON の値へ写す。保存の形(版1)と通信の形は同じ値である。
    pub fn to値(&self) -> Value {
        serde_json::to_value(&self.シートlist).unwrap_or_else(|理由| panic!("仕様シートは文字列の鍵だけの JSON へ写せるという前提が破られた: {理由}"))
    }
}
