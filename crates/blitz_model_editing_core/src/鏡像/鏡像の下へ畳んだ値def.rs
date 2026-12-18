//! @proof 鏡像の下へ畳んだ値: 並べ替えで鏡像の層の下へ畳んだ値(層・シェイプキーの列・変位の列)と、畳むときに捨てた像の側の値の数の組。

use blitz_design::M不変Data;

use super::像の側の失われる値の数def::像の側の失われる値の数;

/// @proof @purpose 鏡像の下へ畳んだ値とは、並べ替えで鏡像の層の下へ動かした層の値(層そのもの・シェイプキーの列・変位の列)を元の側へ畳んだ結果と、畳むときに捨てた像の側の値の数の組のことである。
/// 捨てた数は、並べ替えを断るか、捨てて動かすかの判断に使う。
#[derive(Debug, Clone)]
pub(crate) struct 鏡像の下へ畳んだ値<値> {
    値: 値,
    捨てる数: 像の側の失われる値の数,
}

impl<値: Clone> M不変Data for 鏡像の下へ畳んだ値<値> {}

impl<値> 鏡像の下へ畳んだ値<値> {
    pub(crate) fn from値と捨てる数(値: 値, 捨てる数: 像の側の失われる値の数) -> Self {
        Self { 値, 捨てる数 }
    }

    // @explain 捨てるものが無かった結果。畳まずにそのまま返す層に使う。
    pub(crate) fn from捨てるものが無い値(値: 値) -> Self {
        Self::from値と捨てる数(値, 像の側の失われる値の数::default())
    }

    pub(crate) fn 捨てる数(&self) -> 像の側の失われる値の数 {
        self.捨てる数
    }

    pub(crate) fn 値(&self) -> &値 {
        &self.値
    }

    pub(crate) fn into値(self) -> 値 {
        self.値
    }

    // @explain 値だけを別の値へ写した結果。捨てる数は変えない。
    #[must_use]
    pub(crate) fn 値を写す<他>(self, 写す: impl FnOnce(値) -> 他) -> 鏡像の下へ畳んだ値<他> {
        鏡像の下へ畳んだ値 {
            値: 写す(self.値), 捨てる数: self.捨てる数
        }
    }
}
