//! @explain @coupled @purpose @see @contract 建物の格子の型契約。建物エディターが編集する升目の複体を、素データ様式でブラウザとサーバーが共有する。
//!
//! トップレベルを「格子」と「装飾」の2区画に切るのは、検査に乗らない自由配置の飾りを後から足すときに、
//! 欄の順番を組み替えずに済ませるためである。装飾の区画は初版が欄を1つも持たない。
//!
//! 形式バージョンのコピーがアセットコンパイラ側(`建物の格子のソース/source.rs`)にもある。両者が食い違うと
//! 読みが必ず「形式版に対応していない」で落ちる。一致は`cargo xtask conform`の定数の組が見る。
//! 参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断8」

#[path = "建物の格子def/cell.rs"]
mod cell;
#[path = "建物の格子def/listing.rs"]
mod listing;
#[path = "建物の格子def/opening.rs"]
mod opening;
#[path = "建物の格子def/ソースへの変換.rs"]
mod ソースへの変換;

use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

use super::建物外形カタログdef::建物の入口方向;
use super::建物定義の識別子::建物定義ID;
use super::数値の確認::check有限であること;
use super::検証error::資源の確認Error;

pub use cell::{升目の宣言, 升目の屋根, 升目の床, 升目の座標};
pub use listing::建物の格子の一覧項目;
pub use opening::{はめ口の値, 壁Kind, 壁の外面の飾り};

pub const 建物の格子の現在の形式版: u32 = 1;

/// @explain 検査に乗らない自由配置の飾りを収める区画。初版は欄を1つも持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub struct 建物の格子の装飾 {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub struct 升目の複体 {
    pub 根の升目: 升目の座標,
    pub 升目一覧: Vec<升目の宣言>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[allow(non_snake_case)]
pub struct 建物の格子 {
    pub 形式版: u32,
    #[cfg_attr(feature = "typescript", ts(type = "string"))]
    pub 建物定義ID: 建物定義ID,
    pub 表示名: String,
    pub 入口のローカル方向: 建物の入口方向,
    pub 格子: 升目の複体,
    pub 装飾: 建物の格子の装飾,
}

impl 建物の格子 {
    /// @contract @coupled @rejected @explain 形式版と表示名と入口方向の欄そのものを見る。升目の組み合わせが成り立つかは、
    /// アセットコンパイラのベイ格子への解決が受け持つ(検査の正本を2つ持たない)。
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        if self.形式版 != 建物の格子の現在の形式版 {
            return Err(資源の確認Error::参照先が存在しない {
                フィールド名: "建物の格子.形式版",
                値: self.形式版.to_string(),
            });
        }
        if self.表示名.trim().is_empty() {
            return Err(資源の確認Error::識別子が空);
        }
        check有限であること("建物の格子.入口のローカル方向.x", f64::from(self.入口のローカル方向.x))?;
        check有限であること("建物の格子.入口のローカル方向.z", f64::from(self.入口のローカル方向.z))?;
        Ok(())
    }
}
