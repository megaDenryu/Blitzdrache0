//! @explain @purpose @coupled @see 骨格のファイルの更新番号: 骨格のファイルのモデルの骨格か消した骨の重みの移し先Mapを変えた適用(取り消しの適用を含む)のたびに1つ進め、戻さない番号。
//! 重みを読む層5の控えは、骨格のファイルの識別子とこの番号を鍵に入れる。骨を消すと、プレハブの形を変えずに読んだ重みが変わるためである。保存しない。
//! 参照: `_doc/設計/骨格のファイルの実装の設計.md` の判断A5。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract 骨格のファイルの更新番号とは、骨格のファイルのモデルの骨格か消した骨の重みの移し先Mapを変えた適用のたびに1つ進め、取り消しでも戻さない番号のことである。骨格のファイルを作ったときと、ファイルから読んだときは0である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct 骨格のファイルの更新番号(u64);

impl M不変Data for 骨格のファイルの更新番号 {}
impl MValueObject for 骨格のファイルの更新番号 {}

impl 骨格のファイルの更新番号 {
    pub const fn 番号(&self) -> u64 {
        self.0
    }

    // @contract 次の更新番号。u64 を使い切ることは、1秒に10億回進めても500年以上起きない。
    #[must_use]
    pub(crate) fn calc次の更新番号(&self) -> Self {
        match self.0.checked_add(1) {
            Some(番号) => Self(番号),
            None => panic!("骨格のファイルの更新番号は u64 を使い切らないはずである(使い切ったのはバグである)"),
        }
    }
}
