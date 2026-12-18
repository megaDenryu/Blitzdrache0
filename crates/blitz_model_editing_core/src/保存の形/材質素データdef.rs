//! @explain @see 材質1つの保存の形。識別子・名前・線形の基本色(赤・緑・青の3成分)・基本色の画像の識別子(無いこともある)・粗さ・金属度を持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4。

use serde::{Deserialize, Serialize};

use super::材質の値の確認Error;
use crate::{材質, 材質の係数, 材質の名前, 材質の識別子, 画像の識別子, 線形の色};

#[derive(Serialize, Deserialize)]
pub(super) struct 材質素データ {
    識別子: u32,
    名前: String,
    基本色: [f32; 3], // 赤・緑・青の順
    基本色の画像: Option<u32>,
    粗さ: f32,
    金属度: f32,
}

impl 材質素データ {
    pub(super) fn from材質(識別子: 材質の識別子, 材質: &材質) -> Self {
        Self {
            識別子: 識別子.番号(),
            名前: 材質.名前().文字列().to_owned(),
            基本色: 材質.基本色().成分(),
            基本色の画像: 材質.基本色の画像().map(|画像| 画像.番号()),
            粗さ: 材質.粗さ().値(),
            金属度: 材質.金属度().値(),
        }
    }

    // @explain 名前と、基本色・粗さ・金属度の範囲を確認して、材質の識別子と材質にする。基本色の画像が名前付きの画像Mapにあるかは、モデル全体の値を作るときに確認する。
    pub(super) fn try_into材質(self) -> Result<(材質の識別子, 材質), 材質の値の確認Error> {
        let 材質 = 材質::from名前(材質の名前::try_from文字列(&self.名前).map_err(材質の値の確認Error::名前が使えない)?)
            .with基本色(線形の色::try_from成分(self.基本色)?)
            .with基本色の画像(self.基本色の画像.map(画像の識別子::from番号))
            .with粗さ(材質の係数::try_from値(self.粗さ)?)
            .with金属度(材質の係数::try_from値(self.金属度)?);
        Ok((材質の識別子::from番号(self.識別子), 材質))
    }
}
