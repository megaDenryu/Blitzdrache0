//! シーンビューの番号: 開いているシーンビュー1枚を見分ける、0から数えた番号。シーンビューは何枚でも開けるため番号で見分け、パネルの番号が持つ。

use blitz_design::{MValueObject, M不変Data};

/// シーンビューの番号とは、開いているシーンビューを見分ける、0から数えた番号のことである。閉じたシーンビューの番号は、新しく開くシーンビューへ配り直してよい。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
#[repr(transparent)]
pub struct シーンビューの番号 {
    番号: u32,
}

impl M不変Data for シーンビューの番号 {}
impl MValueObject for シーンビューの番号 {}

impl シーンビューの番号 {
    /// 初めて起動したときに開く、最初のシーンビューの番号。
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

    /// タブに出す題名。最初の番号は「シーンビュー」、ほかは1から数えた番号を添える(例「シーンビュー 2」)。
    pub fn 題名(self) -> String {
        match self.番号 {
            0 => "シーンビュー".to_string(),
            番号 => format!("シーンビュー {}", u64::from(番号) + 1),
        }
    }
}
