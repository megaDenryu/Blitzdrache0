//! 通信で運ぶ、編集ファイルの更新番号の値。層3は番号から版を作るメソッドを出さないため、Web の契約は番号のまま受け、今の版の番号と比べる。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::編集ファイルの更新番号;
use serde::{Deserialize, Serialize};

/// 編集ファイルの更新番号の値とは、ブラウザと Web の契約がやり取りする、編集ファイルの更新番号を表す番号のことである。同じ開いている編集ファイルの中でだけ比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct 編集ファイルの更新番号の値(u64);

impl M不変Data for 編集ファイルの更新番号の値 {}
impl MValueObject for 編集ファイルの更新番号の値 {}

impl 編集ファイルの更新番号の値 {
    /// 通信で受けた番号を包む。
    pub fn from番号(番号: u64) -> Self {
        Self(番号)
    }

    /// 層3の版の番号を読む。
    pub fn from版(版: 編集ファイルの更新番号) -> Self {
        Self(版.番号())
    }
}
