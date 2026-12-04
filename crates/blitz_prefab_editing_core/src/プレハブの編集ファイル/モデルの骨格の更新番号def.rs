//! モデルの骨格の更新番号: プレハブのモデルの骨格を変えた適用(取り消しの適用を含む)のたびに1つ進め、戻さない番号。保存は、この番号が前の保存と同じなら、モデルの骨格の塊を組み直さずに前の塊を使う。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約1・契約3。

use blitz_design::{MValueObject, M不変Data};

/// モデルの骨格の更新番号とは、プレハブのモデルの骨格を変えた適用のたびに1つ進め、戻さない番号のことである。プレハブを作ったときと、ファイルから読んだときは0である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct モデルの骨格の更新番号(u64);

impl M不変Data for モデルの骨格の更新番号 {}
impl MValueObject for モデルの骨格の更新番号 {}

impl モデルの骨格の更新番号 {
    /// 番号。
    pub const fn 番号(&self) -> u64 {
        self.0
    }

    // 次の更新番号。u64 を使い切ることは、1秒に10億回進めても500年以上起きない。
    pub(crate) fn 次(&self) -> Self {
        match self.0.checked_add(1) {
            Some(番号) => Self(番号),
            None => panic!("モデルの骨格の更新番号は u64 を使い切らない(破れたのはバグである)"),
        }
    }
}
