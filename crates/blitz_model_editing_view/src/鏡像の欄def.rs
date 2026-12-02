//! 鏡像の欄: 操作の層の鏡像の設定を、インスペクターの欄(層3の `インスペクターの欄`)で見せ、確定した値から新しい鏡像の設定を作る。
//! 項目は、鏡の面の法線の軸(X・Y・Z の選択肢の欄)と、軸の上での鏡の面の位置(メートル)の2つである。
//! 欄の識別子は層の識別子を含む(`モデル編集の欄::鏡像`)ため、欄の記述を作るときに、どの層の欄かを受け取る。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{インスペクターの欄, 座標軸, 欄の値, 欄の数値, 欄の見出し, 欄の選択肢};
use blitz_model_editing_core::{層の識別子, 鏡像の設定};

use crate::モデル編集の欄def::モデル編集の欄;
use crate::欄の値の変換::{try_to座標軸, try_to長さ};
use crate::欄の確定errordef::欄の確定Error;

/// 鏡像の項目とは、鏡像の設定の欄1つ分の区別(軸・面の位置)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 鏡像の項目 {
    /// 鏡の面の法線の軸。
    軸,
    /// 軸の上での鏡の面の位置。
    面の位置,
}

impl M不変Data for 鏡像の項目 {}
impl MValueObject for 鏡像の項目 {}

impl 鏡像の項目 {
    /// 欄に並べる順の、2つの項目。
    pub(crate) const 全部: [Self; 2] = [Self::軸, Self::面の位置];

    /// 欄の見出し。
    pub(crate) fn 見出し(self) -> &'static str {
        match self {
            Self::軸 => "鏡の軸",
            Self::面の位置 => "鏡の面の位置",
        }
    }

    /// この項目の、層の鏡像の設定の今の値を出す欄。利用者が書き換えられる。
    pub(crate) fn 欄(self, 層: 層の識別子, 設定: &鏡像の設定) -> インスペクターの欄<モデル編集の欄> {
        インスペクターの欄::from書き換えられる値(欄の見出し::new(self.見出し()), モデル編集の欄::鏡像 { 層, 項目: self }, self.欄の今の値(設定))
    }

    /// 確定した欄の値で、この項目だけを置き換えた鏡像の設定。面の位置の範囲は、鏡像の設定を作る関数が確認する。
    pub(crate) fn try_calc置き換えた設定(self, 設定: &鏡像の設定, 新しい値: &欄の値) -> Result<鏡像の設定, 欄の確定Error> {
        let 今の材料 = 設定.to材料();
        let 材料 = match self {
            Self::軸 => 今の材料.with軸(try_to座標軸(新しい値)?),
            Self::面の位置 => 今の材料.with面の位置(try_to長さ(新しい値)?),
        };
        Ok(鏡像の設定::try_from材料(材料)?)
    }

    // 鏡像の設定のこの項目の今の値を、欄の値にする。軸は X・Y・Z から選ぶ選択肢にする。
    fn 欄の今の値(self, 設定: &鏡像の設定) -> 欄の値 {
        match self {
            Self::軸 => 欄の値::選択肢(欄の選択肢::from今の名前と選べる名前list(設定.軸().表記().to_owned(), 座標軸::全部.iter().map(|軸| 軸.表記().to_owned()).collect())),
            Self::面の位置 => 欄の値::メートル(欄の数値::new(f64::from(設定.面の位置().値()))),
        }
    }
}
