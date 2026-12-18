//! @explain @purpose 重なりの添字の寄せ規則: ファイルの1辺の格子点の数を持ち、重なりを含む焼きの高さ格子の標本ごとに、高さをコピーする元のファイルの格子点を答える値。
//!
//! 世界から切り離した高さ場は重なりを持たないため、焼きの高さ格子の重なりは、高さ場の縁の格子点の高さを外へコピーして埋める。隣のチャンクの高さの出どころがほかに無いためである。世界の高さの格子を焼くときは、この規則を使わず、重なりを隣のチャンクの格子点から取る。

use blitz_chunk_editing_core::チャンクの格子点の範囲;
use blitz_design::{MValueObject, M不変Data};

/// @contract 重なりの添字の寄せ規則とは、ファイルの1辺の格子点の数のことである。数は1以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 重なりの添字の寄せ規則 {
    ファイルの辺: usize,
}

impl M不変Data for 重なりの添字の寄せ規則 {}
impl MValueObject for 重なりの添字の寄せ規則 {}

impl 重なりの添字の寄せ規則 {
    /// @coupled @explain 焼きの高さ格子の重なりの幅。中央差分の法線に要る1点ぶんであり、世界の高さの格子を焼くときの幅と同じ値を使う。
    pub(super) const 重なり幅: u8 = チャンクの格子点の範囲::焼きの重なり幅;

    /// @contract ファイルの1辺の格子点の数から作る。高さ場の格子の寸法が2以上を保証する。
    pub(super) fn fromファイルの辺(一辺の格子点の数: u16) -> Self {
        Self {
            ファイルの辺: usize::from(一辺の格子点の数)
        }
    }

    /// @explain 焼きの高さ格子の行優先の標本の順に、高さをコピーする元のファイルの格子点の添字(行優先)を並べる。
    pub(super) fn iter重なり込みのファイルの添字(self) -> impl Iterator<Item = usize> {
        let 保存の辺 = self.ファイルの辺 + 2 * usize::from(Self::重なり幅);
        (0..保存の辺).flat_map(move |保存の行| (0..保存の辺).map(move |保存の列| self.ファイルの添字へ寄せる(保存の行) * self.ファイルの辺 + self.ファイルの添字へ寄せる(保存の列)))
    }

    // @explain 重なりを含む保存の添字を、ファイルの添字の範囲(0から辺の格子点の数より1少ない数まで)へ寄せる。重なりの点は最も近い縁の格子点を指す。
    fn ファイルの添字へ寄せる(self, 保存の添字: usize) -> usize {
        保存の添字.saturating_sub(usize::from(Self::重なり幅)).min(self.ファイルの辺 - 1)
    }
}
