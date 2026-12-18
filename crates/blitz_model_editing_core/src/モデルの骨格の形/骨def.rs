//! @explain 骨: 骨格の中の骨1本。識別子と、親と、バインド姿勢での配置の組。

use blitz_design::{MEntity, M不変Data, M不変Entity};

use super::{骨の識別子, 骨の配置};

/// @explain @contract 骨とは、骨格の中の骨1本の、識別子と、親の骨の識別子(根の骨なら無い)と、バインド姿勢での配置の組のことである。同一性は骨の識別子で決まる。親が骨格にあることは、骨格が守る。
/// 骨はつながらない。子の根は親の先と別の値であり、親を動かしても子は動かない。
#[derive(Debug, Clone, PartialEq)]
pub struct 骨 {
    識別子: 骨の識別子,
    親: Option<骨の識別子>,
    配置: 骨の配置,
}

impl M不変Data for 骨 {}
impl M不変Entity for 骨 {}

impl MEntity for 骨 {
    type 識別子 = 骨の識別子;

    fn 識別子(&self) -> &骨の識別子 {
        &self.識別子
    }
}

impl 骨 {
    // @explain @contract 識別子と親と配置から骨を作る。親が骨格にあることは、骨格を作るときに確認する。
    pub(crate) fn from識別子と親と配置(識別子: 骨の識別子, 親: Option<骨の識別子>, 配置: 骨の配置) -> Self {
        Self { 識別子, 親, 配置 }
    }

    /// @explain 親の骨の識別子。根の骨なら `None` である。
    pub fn 親(&self) -> Option<骨の識別子> {
        self.親
    }

    /// @explain バインド姿勢での配置。
    pub fn 配置(&self) -> 骨の配置 {
        self.配置
    }

    // @explain @contract 親を置き換えた骨。親が骨格にあることは、書き換えた骨格を作るときに確認する。
    #[must_use]
    pub(crate) fn with親を置き換えた(&self, 親: Option<骨の識別子>) -> Self {
        Self { 親, ..self.clone() }
    }

    // @contract @explain 配置を置き換えた骨。子の骨は動かさない(骨はつながらない)。
    #[must_use]
    pub(crate) fn with配置を置き換えた(&self, 配置: 骨の配置) -> Self {
        Self { 配置, ..self.clone() }
    }
}
