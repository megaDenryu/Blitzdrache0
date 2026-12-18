//! @explain 後から付ける部品。

use blitz_design::M不変Data;

use super::{割合の点, 器官の定義, 終点を指す出し方, 茎の名前, 茎の定義};

/// @explain 後から付ける茎とは、置きたい終点が先に決まっている子の茎のことである。付け根は、付け先の茎の上の終点にいちばん近い位置になる。
#[derive(Debug, Clone)]
pub struct 後から付ける茎 {
    出し方: 終点を指す出し方,
    茎: 茎の定義,
}

impl M不変Data for 後から付ける茎 {}

impl 後から付ける茎 {
    pub const fn from出し方と茎(出し方: 終点を指す出し方, 茎: 茎の定義) -> Self {
        Self { 出し方, 茎 }
    }

    pub const fn 出し方(&self) -> 終点を指す出し方 {
        self.出し方
    }

    pub const fn 茎(&self) -> &茎の定義 {
        &self.茎
    }
}

/// @explain 後から付ける器官とは、置きたい位置が先に決まっている器官のことである。付け根は、付け先の茎の上の位置にいちばん近い位置になる。
#[derive(Debug, Clone)]
pub struct 後から付ける器官 {
    位置: 割合の点,
    器官: 器官の定義,
}

impl M不変Data for 後から付ける器官 {}

impl 後から付ける器官 {
    pub const fn from位置と器官(位置: 割合の点, 器官: 器官の定義) -> Self {
        Self { 位置, 器官 }
    }

    pub const fn 位置(&self) -> 割合の点 {
        self.位置
    }

    pub const fn 器官(&self) -> &器官の定義 {
        &self.器官
    }
}

#[derive(Debug, Clone)]
pub enum 後から付ける中身 {
    茎(後から付ける茎),
    器官(後から付ける器官),
}

impl M不変Data for 後から付ける中身 {}

impl 後から付ける中身 {
    /// @explain 付け先の茎の上でいちばん近い位置を探す目標の点(茎なら終点、器官なら位置)。
    pub const fn calc目標(&self) -> 割合の点 {
        match self {
            Self::茎(茎) => 茎.出し方.終点(),
            Self::器官(器官) => 器官.位置,
        }
    }
}

/// @explain @purpose 後から付ける部品とは、場面の定義のあとで、付け先の根の茎の上でいちばん近い位置へ付ける茎か器官のことである。クローバーの葉のように、置きたい位置が先に決まっているものに使う。
#[derive(Debug, Clone)]
pub struct 後から付ける部品 {
    付け先list: Vec<茎の名前>,
    中身: 後から付ける中身,
}

impl M不変Data for 後から付ける部品 {}

impl 後から付ける部品 {
    /// @explain 付け先の根の茎の名前の列と中身から作る。付け先の中でいちばん近い茎に付く。
    pub const fn from付け先listと中身(付け先list: Vec<茎の名前>, 中身: 後から付ける中身) -> Self {
        Self { 付け先list, 中身 }
    }

    pub fn 付け先list(&self) -> &[茎の名前] {
        &self.付け先list
    }

    pub const fn 中身(&self) -> &後から付ける中身 {
        &self.中身
    }
}
