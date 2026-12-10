//! 箱の寸法の項目: 箱の寸法の、軸ごとの項目。

use blitz_design::{MValueObject, M不変Data};

/// 箱の寸法の項目とは、箱の寸法が軸ごとに持つ項目のことである。幅は x、高さは y、奥行きは z の向きである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 箱の寸法の項目 {
    /// 幅(x の向き)。
    幅,
    /// 奥行き(z の向き)。
    奥行き,
    /// 高さ(y の向き)。
    高さ,
}

impl M不変Data for 箱の寸法の項目 {}
impl MValueObject for 箱の寸法の項目 {}

impl 箱の寸法の項目 {
    /// 項目の名前。利用者に見せる文に使う。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::幅 => "幅(X)",
            Self::奥行き => "奥行き(Z)",
            Self::高さ => "高さ(Y)",
        }
    }
}
