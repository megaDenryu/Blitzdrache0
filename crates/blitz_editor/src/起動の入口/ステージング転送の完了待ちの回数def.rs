//! レンダラーがステージング転送の完了を待った回数。レンダラーを作ってからの累計と、2つの時点の累計の差を表す。
//! 本体は呼び出しの直前と直後に読んだ累計の差を渡す。差で数えるのは、開発用の起動が描いた後に行う読み戻しの待ちを数えないためである。

use blitz_design::{M不変Data, M観測結果};
use blitz_render::レンダラー;

/// ステージング転送の完了待ちの回数とは、レンダラーがステージング転送の完了を待った回数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ステージング転送の完了待ちの回数 {
    回数: u64,
}

impl M不変Data for ステージング転送の完了待ちの回数 {}
impl M観測結果 for ステージング転送の完了待ちの回数 {}

impl ステージング転送の完了待ちの回数 {
    pub(crate) fn fromレンダラー(レンダラー: &レンダラー) -> Self {
        Self::from回数(レンダラー.観測().ステージング転送の完了待ちの回数())
    }

    fn from回数(回数: u64) -> Self {
        Self { 回数 }
    }

    #[must_use]
    pub(crate) fn calc前から増えた回数(self, 前: Self) -> Self {
        Self {
            回数: self.回数.saturating_sub(前.回数)
        }
    }

    /// 回数。
    pub fn 回数(self) -> u64 {
        self.回数
    }
}
