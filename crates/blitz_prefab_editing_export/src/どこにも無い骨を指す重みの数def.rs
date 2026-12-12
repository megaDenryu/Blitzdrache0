//! スキンの形1つについて、どこにも無い骨を指す重みの組をコンパイルで除いた数。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形の識別子;

/// どこにも無い骨を指す重みの数とは、スキンの形1つについて、どこにも無い骨(今ある骨でも消した骨でもない骨)を指すために、コンパイルで除いた重みの組の数のことである。元の頂点ごとのスキンウェイトの列で数え、出力の頂点の数ではない。数を画面に出すか記録に残すかは、書き出しを呼ぶ側が決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct どこにも無い骨を指す重みの数 {
    形: 形の識別子,
    組の数: usize,
}

impl M不変Data for どこにも無い骨を指す重みの数 {}
impl MValueObject for どこにも無い骨を指す重みの数 {}

impl どこにも無い骨を指す重みの数 {
    pub(crate) const fn new(形: 形の識別子, 組の数: usize) -> Self {
        Self { 形, 組の数 }
    }

    /// 重みを数えたスキンの形。
    pub const fn 形(&self) -> 形の識別子 {
        self.形
    }

    /// 除いた重みの組の数。
    pub const fn 組の数(&self) -> usize {
        self.組の数
    }
}
