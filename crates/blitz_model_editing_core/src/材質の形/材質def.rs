//! 材質: 面の表面の見え方を決める、不透明な金属粗さの材質の値。

use blitz_design::{MValueObject, M不変Data};

use super::{材質の係数, 材質の名前};
use crate::{画像の識別子, 線形の色};

/// 材質とは、面の表面の見え方を決める不透明な材質の値であり、名前・線形の基本色・基本色の画像(無いこともある)・粗さ・金属度の組のことである。
/// 基本色の画像があれば、画像の色に基本色を掛けて使う。粗さと金属度は同じ種類の数なので、`from名前` の既定の値から `with〜` で1つずつ置き換えて作る。
#[derive(Debug, Clone, PartialEq)]
pub struct 材質 {
    名前: 材質の名前,
    基本色: 線形の色,
    基本色の画像: Option<画像の識別子>,
    粗さ: 材質の係数,
    金属度: 材質の係数,
}

impl M不変Data for 材質 {}
impl MValueObject for 材質 {}

impl 材質 {
    /// 名前から、既定の値(基本色は線形の0.8の灰色、基本色の画像は無し、粗さ0.5、金属度0)の材質を作る。
    pub fn from名前(名前: 材質の名前) -> Self {
        Self {
            名前,
            基本色: from範囲内の成分([0.8, 0.8, 0.8]),
            基本色の画像: None,
            粗さ: from範囲内の係数(0.5),
            金属度: from範囲内の係数(0.0),
        }
    }

    /// 名前を置き換えた材質。
    #[must_use]
    pub fn with名前(self, 名前: 材質の名前) -> Self {
        Self { 名前, ..self }
    }

    /// 基本色を置き換えた材質。
    #[must_use]
    pub fn with基本色(self, 基本色: 線形の色) -> Self {
        Self { 基本色, ..self }
    }

    /// 基本色の画像を置き換えた材質。None で外す。
    #[must_use]
    pub fn with基本色の画像(self, 基本色の画像: Option<画像の識別子>) -> Self {
        Self { 基本色の画像, ..self }
    }

    /// 粗さを置き換えた材質。
    #[must_use]
    pub fn with粗さ(self, 粗さ: 材質の係数) -> Self {
        Self { 粗さ, ..self }
    }

    /// 金属度を置き換えた材質。
    #[must_use]
    pub fn with金属度(self, 金属度: 材質の係数) -> Self {
        Self { 金属度, ..self }
    }

    /// 指す画像の識別子を、渡した付け替えで置き換えた材質。画像の識別子の付け方が違う別のファイルへ材質を写すときに使う。材質が画像を指す欄は、この1か所で付け替える。
    #[must_use]
    pub fn with画像の識別子を付け替えた(self, 付け替え: impl Fn(画像の識別子) -> 画像の識別子) -> Self {
        let 基本色の画像 = self.基本色の画像.map(付け替え);
        Self { 基本色の画像, ..self }
    }

    /// 材質の名前。
    pub fn 名前(&self) -> &材質の名前 {
        &self.名前
    }

    /// 線形の基本色。
    pub fn 基本色(&self) -> 線形の色 {
        self.基本色
    }

    /// 基本色の画像の識別子。無ければ None を返す。
    pub fn 基本色の画像(&self) -> Option<画像の識別子> {
        self.基本色の画像
    }

    /// 粗さ。
    pub fn 粗さ(&self) -> 材質の係数 {
        self.粗さ
    }

    /// 金属度。
    pub fn 金属度(&self) -> 材質の係数 {
        self.金属度
    }
}

fn from範囲内の成分(成分: [f32; 3]) -> 線形の色 {
    match 線形の色::try_from成分(成分) {
        Ok(色) => 色,
        Err(理由) => panic!("渡した成分は0以上1以下である(破れたのはバグである): {理由}"),
    }
}

fn from範囲内の係数(値: f32) -> 材質の係数 {
    match 材質の係数::try_from値(値) {
        Ok(係数) => 係数,
        Err(理由) => panic!("渡した値は0以上1以下である(破れたのはバグである): {理由}"),
    }
}
