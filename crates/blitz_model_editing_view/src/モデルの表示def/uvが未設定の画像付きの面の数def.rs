//! @explain @purpose UVが未設定の画像付きの面の数: 基本色の画像を持つ材質の面のうち、UV を置いていない角を持つ面の数。層6が、扱う形の鍵ごとに1回、お知らせ欄へ出す(揃えの失敗と同じ知らせ方。境目の契約の設計の U7 の節)。
//! 未設定の角はテクスチャ座標 (0, 0)(画像の左上)で描くので、面は描けるが、利用者の思う色にならない。描画を止めずに知らせる。

use std::fmt;
use std::num::NonZeroUsize;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{位相つきのメッシュ, 面の角のUV};
use blitz_model_runtime_mesh::材質スロットの割り振り;

use super::描画束の材質list::描画束の材質List;

/// @explain UVが未設定の画像付きの面の数とは、基本色の画像を持つ材質を割り当てた面のうち、UV を置いていない角(UV の属性が無いメッシュでは全部の角)を持つ面の数(1以上)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UVが未設定の画像付きの面の数 {
    面の数: NonZeroUsize,
}

impl M不変Data for UVが未設定の画像付きの面の数 {}
impl MValueObject for UVが未設定の画像付きの面の数 {}

impl UVが未設定の画像付きの面の数 {
    /// @explain @purpose メッシュの面のうち、割り振りのスロットの材質が基本色の画像を持ち、UV が未設定の角を持つ面を数える。1つも無ければ None を返す。面の角の数に比例する計算コストなので、割り振りか材質Mapか UV の列が替わったときだけ数える(`面の材質の控え::uvが未設定の面の集計を揃える`)。
    pub(super) fn find(メッシュ: &位相つきのメッシュ, 割り振り: &材質スロットの割り振り, 材質: &描画束の材質List) -> Option<Self> {
        let uvlist = メッシュ.属性map().uvlist();
        let mut 角の通し番号 = 0_usize;
        let mut 面の数 = 0_usize;
        for (面の添字, 面) in メッシュ.面list().iter().enumerate() {
            let 角の数 = 面.角list().len();
            let 角の範囲 = 角の通し番号..角の通し番号 + 角の数;
            角の通し番号 += 角の数;
            if !材質.画像を持つスロットか(割り振り.面のスロット(面の添字)) {
                continue;
            }
            let 未設定の角がある = uvlist.is_none_or(|列| 列.get(角の範囲).is_none_or(|角のuvlist| 角のuvlist.contains(&面の角のUV::未設定)));
            面の数 += usize::from(未設定の角がある);
        }
        NonZeroUsize::new(面の数).map(|面の数| Self { 面の数 })
    }

    pub fn 面の数(&self) -> NonZeroUsize {
        self.面の数
    }
}

impl fmt::Display for UVが未設定の画像付きの面の数 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "画像を貼る材質の面のうち{}面に、UV を置いていない角がある(その角は画像の左上の色で描く)", self.面の数)
    }
}
