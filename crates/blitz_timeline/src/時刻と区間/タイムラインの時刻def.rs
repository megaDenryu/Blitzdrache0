//! @explain @purpose @contract タイムラインの上の1点を表す時刻。刻みと独立した整数で持つため、何度再生しても同じ呼び出しが同じ順で起きる。
//! 1/60秒の刻みの整数にしない理由は、楽曲の拍・音声の時計・刻みの長さの構成値と割り切れないためである。
//! 時刻どうしを足す計算は置かない。時刻に足し引きするのは時間差(`タイムラインの時間差`)であり、時刻どうしの差が時間差になる。

use blitz_design::{MValueObject, M不変Data};

use crate::タイムラインの時間差;

/// @explain タイムラインの時刻とは、タイムラインの先頭を0として、1/705,600,000秒(フリック)の整数個で表す、タイムラインの上の1点のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct タイムラインの時刻(i64);

impl M不変Data for タイムラインの時刻 {}
impl MValueObject for タイムラインの時刻 {}

impl タイムラインの時刻 {
    /// @external @purpose 1秒のフリックの個数。1秒あたり 60・120・144 回の画面更新(リフレッシュレート)、24・25・30 コマの映像(フレームレート)、44100 と 48000 回の音声の標本(サンプリングレート)が、どれも割り切れる。
    pub const 毎秒のフリック数: i64 = 705_600_000;

    pub const 先頭: Self = Self(0);

    pub const fn fromフリック数(フリック数: i64) -> Self {
        Self(フリック数)
    }

    /// @explain 時刻をフリックの個数で読む。画面の目盛りや保存の形へ直す境界で使う。
    pub const fn フリック数(&self) -> i64 {
        self.0
    }

    /// @explain この時刻に時間差を足した時刻を計算する。整数の範囲を超える分は端へ寄せる。
    #[must_use]
    pub fn calc時間差を足した時刻(self, 差: タイムラインの時間差) -> Self {
        Self(self.0.saturating_add(差.フリック数()))
    }

    /// @explain @contract この時刻に時間差を足した時刻を、端へ寄せずに計算する。整数の範囲を超えるなら断る。
    pub fn try_calc時間差を足した時刻(self, 差: タイムラインの時間差) -> Result<Self, タイムラインの時刻の計算Error> {
        self.0.checked_add(差.フリック数()).map(Self).ok_or(タイムラインの時刻の計算Error::整数に収まらない { 時刻: self, 差 })
    }

    /// @explain この時刻から時間差を引いた時刻を計算する。整数の範囲を超える分は端へ寄せる。
    #[must_use]
    pub fn calc時間差を引いた時刻(self, 差: タイムラインの時間差) -> Self {
        Self(self.0.saturating_sub(差.フリック数()))
    }

    /// @explain @contract @coupled 始点からこの時刻までの時間差を計算する。始点より後なら正になる。整数の範囲を超える分は端へ寄せる。
    /// 前提: 差が i64 に収まる。クリップの区間の構築が、クリップの中の時刻とクリップの始まりについてこれを保証する。
    pub fn calc始点からの時間差(self, 始点: Self) -> タイムラインの時間差 {
        タイムラインの時間差::fromフリック数(self.0.saturating_sub(始点.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum タイムラインの時刻の計算Error {
    #[error("時刻({時刻:?})に時間差({差:?})を足すと、時刻の整数に収まらない")]
    整数に収まらない {
        時刻: タイムラインの時刻,
        差: タイムラインの時間差,
    },
}

impl M不変Data for タイムラインの時刻の計算Error {}
impl MValueObject for タイムラインの時刻の計算Error {}
