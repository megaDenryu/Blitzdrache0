use blitz_design::{MValueObject, M不変Data};

/// この描画の描き方とは、画面の自動テストのある描画が、描くだけか、描いて提示画像を読み戻すかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum この描画の描き方 {
    描くだけ,
    描いて提示画像を読み戻す,
}

impl M不変Data for この描画の描き方 {}
impl MValueObject for この描画の描き方 {}

impl この描画の描き方 {
    /// 計画の最後の描画なら提示画像を読み戻し、それ以外は描くだけにする。
    pub(crate) fn from最後の描画か(最後の描画か: bool) -> Self {
        if 最後の描画か { Self::描いて提示画像を読み戻す } else { Self::描くだけ }
    }
}
