//! 動く個体の描画先。1体の動く個体が、どの束のどの描画対象のどの個体として描かれるかを指し示す値である。
//! ホストが描画束の割り当てを決めて組み、世界実行が台帳へ載せるときに読む。世界実行は束IDの定数を持たない。
//!
//! 注意: 世界実行の組み立てへ渡す描画先の束IDと、動く個体を描画束へ宣言する呼び出しへ渡す束IDは、同じ束を指さなければならない。
//! 食い違うと、動く個体はその束に宣言されず、エラーにならずに静止したまま描かれる。
//! 参照: `_doc/設計/世界実行のクレートの切り出しの実装の設計.md`「2.1」。

use blitz_render::描画束ID;

/// 1体の動く個体が、どの束のどの描画対象のどの個体として描かれるか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 動く個体の描画先 {
    束id: 描画束ID,
    描画対象添字: usize,
    個体添字: u32,
}

impl 動く個体の描画先 {
    pub(crate) const fn new(束id: 描画束ID, 描画対象添字: usize, 個体添字: u32) -> Self {
        Self { 束id, 描画対象添字, 個体添字 }
    }

    pub(in crate::世界実行def) fn 束id(self) -> 描画束ID {
        self.束id
    }

    pub(in crate::世界実行def) fn 描画対象添字(self) -> usize {
        self.描画対象添字
    }

    pub(in crate::世界実行def) fn 個体添字(self) -> u32 {
        self.個体添字
    }
}
