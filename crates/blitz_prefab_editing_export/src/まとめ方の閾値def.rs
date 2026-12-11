//! まとめ方の閾値は、配置数と出力頂点数からインスタンスで描くかを決める。

use blitz_design::{MValueObject, M不変Data};

/// 同じ根の中で同じ形を指すゲームオブジェクトの数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 同じ形の配置数(usize);

impl 同じ形の配置数 {
    /// 個数から作る。
    pub const fn new(個数: usize) -> Self {
        Self(個数)
    }
}

impl M不変Data for 同じ形の配置数 {}
impl MValueObject for 同じ形の配置数 {}

/// 最終結果のメッシュにある面の角の総数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 出力頂点数(usize);

impl 出力頂点数 {
    /// 個数から作る。
    pub const fn new(個数: usize) -> Self {
        Self(個数)
    }
}

impl M不変Data for 出力頂点数 {}
impl MValueObject for 出力頂点数 {}

/// 両方の下限を満たす形をインスタンスにする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct まとめ方の閾値 {
    配置数の下限: 同じ形の配置数,
    頂点数の下限: 出力頂点数,
}

impl M不変Data for まとめ方の閾値 {}
impl MValueObject for まとめ方の閾値 {}

impl まとめ方の閾値 {
    /// 呼び手が選んだ二つの下限を使う。
    pub const fn new(配置数の下限: 同じ形の配置数, 頂点数の下限: 出力頂点数) -> Self {
        Self { 配置数の下限, 頂点数の下限 }
    }

    pub(crate) fn インスタンスにするか(self, 配置数: 同じ形の配置数, 頂点数: 出力頂点数) -> bool {
        配置数 >= self.配置数の下限 && 頂点数 >= self.頂点数の下限
    }

    /// 測定前の仮の値。第9段階で実アセットと基本形の配置数と頂点数を変え、まとめる場合とインスタンスで描く場合のGPU時間と描画命令数を測る。
    /// 実装の設計の決め6に従い、9標本の中央値でインスタンスが速くなる境を選び、CPUでメッシュを組む費用も記録する。
    pub const 仮の値: Self = Self {
        配置数の下限: 同じ形の配置数(2),
        頂点数の下限: 出力頂点数(0),
    };
}
