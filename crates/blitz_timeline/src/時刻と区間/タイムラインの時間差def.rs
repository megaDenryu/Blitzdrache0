//! @explain @purpose @contract タイムラインの2つの時刻の差を表す時間差。時刻(タイムラインの上の1点)と取り違えて足し引きできないよう、別の型で持つ。
//! 時刻から時間差を引いた結果は時刻、時刻から時刻を引いた結果は時間差であり、時刻どうしを足す計算は無い。向きを持ち、負の値も取る。

use blitz_design::{MValueObject, M不変Data};

use super::正の時間差def::正の時間差;

/// @explain タイムラインの時間差とは、タイムラインの2つの時刻の差を、1/705,600,000秒(フリック)の整数個で表した、向きを持つ量のことである。後の時刻から前の時刻を引くと正になり、負の値も取る。
/// クリップの長さ、クリップの始まりからの経過、ドラッグの移動量が、この型で運ばれる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct タイムラインの時間差(i64);

impl M不変Data for タイムラインの時間差 {}
impl MValueObject for タイムラインの時間差 {}

impl タイムラインの時間差 {
    pub const fn fromフリック数(フリック数: i64) -> Self {
        Self(フリック数)
    }

    /// @explain 時間差をフリックの個数で読む。画面の横幅や保存の形へ直す境界で使う。
    pub const fn フリック数(&self) -> i64 {
        self.0
    }

    /// @explain 時間差に時間差を足した時間差を計算する。整数の範囲を超える分は端へ寄せる。
    #[must_use]
    pub fn calc別の時間差を足した値(self, 差: Self) -> Self {
        Self(self.0.saturating_add(差.0))
    }

    /// @explain 時間差から時間差を引いた時間差を計算する。整数の範囲を超える分は端へ寄せる。
    #[must_use]
    pub fn calc別の時間差を引いた値(self, 差: Self) -> Self {
        Self(self.0.saturating_sub(差.0))
    }

    /// @explain この時間差を正の時間差で割った正の余り(0以上で割る側の時間差未満)を計算する。ループする動きの時刻を折り返すときに使う。
    #[must_use]
    pub fn calc正の時間差で割った余り(self, 割る側: 正の時間差) -> Self {
        Self(self.0.rem_euclid(割る側.時間差().0))
    }
}
