//! 留めたインスペクターの番号: 開いている留めたインスペクター1枚を見分ける、0から数えた番号。留めたインスペクターは何枚でも開けるため番号で見分け、パネルの番号が持つ。どの番号がどの物を留めているかは、層6が持つ。

use blitz_design::{MValueObject, M不変Data};

/// 留めたインスペクターの番号とは、開いている留めたインスペクターを見分ける、0から数えた番号のことである。閉じた留めたインスペクターの番号は、新しく開く留めたインスペクターへ配り直してよい。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
#[repr(transparent)]
pub struct 留めたインスペクターの番号 {
    番号: u32,
}

impl M不変Data for 留めたインスペクターの番号 {}
impl MValueObject for 留めたインスペクターの番号 {}

impl 留めたインスペクターの番号 {
    /// 最初に開く留めたインスペクターの番号。
    pub const 最初の番号: Self = Self { 番号: 0 };

    /// この番号の次の番号。
    #[must_use]
    pub const fn 次の番号(self) -> Self {
        Self { 番号: self.番号.saturating_add(1) }
    }

    /// 使っている番号のどれとも重ならない、いちばん小さい番号。
    pub fn find最初の空いた番号(使っている番号list: &[Self]) -> Self {
        let mut 番号 = Self::最初の番号;
        while 使っている番号list.contains(&番号) {
            番号 = 番号.次の番号();
        }
        番号
    }
}
