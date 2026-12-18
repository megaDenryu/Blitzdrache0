// @proof @contract 木のノード: ゲームオブジェクトの木の表の1項目。親の識別子(根は持たない)と、兄弟の順に並べた子の識別子の列と、ゲームオブジェクトの中身を持つ。
// 木の中だけで使う値であり、外へは木の読み出し(親・子の列・中身)を通して見せる。

use crate::{ゲームオブジェクト, ゲームオブジェクトの識別子};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 木のノード {
    親: Option<ゲームオブジェクトの識別子>,  // 根だけが None
    子list: Vec<ゲームオブジェクトの識別子>, // 兄弟の順
    ゲームオブジェクト: ゲームオブジェクト,
}

impl 木のノード {
    pub(crate) fn from親と子listとゲームオブジェクト(親: Option<ゲームオブジェクトの識別子>, 子list: Vec<ゲームオブジェクトの識別子>, ゲームオブジェクト: ゲームオブジェクト) -> Self {
        Self { 親, 子list, ゲームオブジェクト }
    }

    pub(crate) fn 親(&self) -> Option<ゲームオブジェクトの識別子> {
        self.親
    }

    pub(crate) fn 子list(&self) -> &[ゲームオブジェクトの識別子] {
        &self.子list
    }

    pub(crate) fn ゲームオブジェクト(&self) -> &ゲームオブジェクト {
        &self.ゲームオブジェクト
    }

    #[must_use]
    pub(crate) fn with親(&self, 親: ゲームオブジェクトの識別子) -> Self {
        Self { 親: Some(親), ..self.clone() }
    }

    #[must_use]
    pub(crate) fn with子list(&self, 子list: Vec<ゲームオブジェクトの識別子>) -> Self {
        Self { 子list, ..self.clone() }
    }

    #[must_use]
    pub(crate) fn withゲームオブジェクト(&self, ゲームオブジェクト: ゲームオブジェクト) -> Self {
        Self { ゲームオブジェクト, ..self.clone() }
    }
}
