//! @proof @explain @purpose 書き出しの所要時間観測結果: 変換・ソースを書く・焼くの3つの工程にかかった時間。呼び手がログへ書く。
//! 3つの時間は書き出しのコマンドが測ってそろえて渡す。呼び手が作る関数を持たないのは、入れ忘れた時間が黙って0秒になる形を作らないためである。

use std::time::Duration;

use blitz_design::{M不変Data, M観測結果};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 書き出しの所要時間観測結果 {
    変換にかかった時間: Duration,
    ソースを書くのにかかった時間: Duration,
    焼くのにかかった時間: Duration,
}

impl M不変Data for 書き出しの所要時間観測結果 {}
impl M観測結果 for 書き出しの所要時間観測結果 {}

impl 書き出しの所要時間観測結果 {
    /// @explain 3つの工程の時間を、測った順にそろえて作る。
    pub(crate) fn from変換にかかった時間とソースを書くのにかかった時間と焼くのにかかった時間(
        変換にかかった時間: Duration, ソースを書くのにかかった時間: Duration, 焼くのにかかった時間: Duration
    ) -> Self {
        Self {
            変換にかかった時間,
            ソースを書くのにかかった時間,
            焼くのにかかった時間,
        }
    }

    pub fn 変換にかかった時間(&self) -> Duration {
        self.変換にかかった時間
    }

    pub fn ソースを書くのにかかった時間(&self) -> Duration {
        self.ソースを書くのにかかった時間
    }

    pub fn 焼くのにかかった時間(&self) -> Duration {
        self.焼くのにかかった時間
    }
}
