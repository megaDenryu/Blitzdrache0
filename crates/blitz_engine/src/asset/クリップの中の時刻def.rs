//! @explain @purpose @coupled @see クリップの中の時刻: アニメーションクリップの始まりからの時間差を、整数のフリック(1/705,600,000秒)で表した値。
//! キーの時刻・クリップの長さ・評価に渡す時刻が、この型で運ばれる。時刻を整数のまま持つのは、区間の境の比較と長さで割った余りの計算を、エディターと同じ整数で行うためである。
//! 単精度の秒から最も近いフリックへ直す計算は `blitz_timeline` の1か所にあり、この型はそれを呼ぶだけである。
//! 参照: `_doc/設計/実行用のアニメーションクリップと評価の実装の設計.md` の判断E1。

use blitz_math::秒;
use blitz_timeline::{タイムラインの時間差, タイムラインの時間差の生成Error};

/// @explain @contract クリップの中の時刻とは、アニメーションクリップの始まりからの時間差を、整数のフリックで表した値のことである。負の値も取る(評価に渡す時刻はクリップの外にあってよい)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct クリップの中の時刻(タイムラインの時間差);

impl クリップの中の時刻 {
    /// @explain タイムラインの時間差から作る。整数のフリックをそのまま持つ。
    pub const fn fromタイムラインの時間差(時間差: タイムラインの時間差) -> Self {
        Self(時間差)
    }

    /// @explain タイムラインの時間差として取り出す。区間探しへ渡すときと、保存形式へ書き出すときに使う。
    pub const fn toタイムラインの時間差(&self) -> タイムラインの時間差 {
        self.0
    }

    /// @explain @contract 単精度の秒を、最も近いフリックの時刻へ直す。ゲームの時計の秒を評価へ渡す境界と、秒で書いたキーの列を写すときに使う。非有限か、扱える範囲を超える秒は断る。
    pub fn try_from秒(指定の秒: 秒) -> Result<Self, クリップの中の時刻の生成Error> {
        match タイムラインの時間差::try_from秒(指定の秒) {
            Ok(時間差) => Ok(Self(時間差)),
            Err(タイムラインの時間差の生成Error::非有限 { .. }) => Err(クリップの中の時刻の生成Error::秒が非有限),
            Err(タイムラインの時間差の生成Error::範囲外 { .. }) => Err(クリップの中の時刻の生成Error::秒が範囲の外),
        }
    }

    // @explain この時刻に長さを足した時刻。ループする動きの継ぎ目のキーの時刻(最初のキーの時刻 + 長さ)を求めるときに使う。
    #[must_use]
    pub(crate) fn calc長さを足した時刻(&self, 長さ: Self) -> Self {
        Self(self.0.calc別の時間差を足した値(長さ.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum クリップの中の時刻の生成Error {
    #[error("秒が非数か無限大である")]
    秒が非有限,
    #[error("秒をフリックへ直すと、扱える範囲を超える")]
    秒が範囲の外,
}
