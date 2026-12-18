//! @purpose @explain @see 映しているモデルの有無: シーンビューがモデル編集のパネルの扱う形(モデル)を映しているかどうか。床の格子は、モデルを映しているときだけ出す(説明書「3.13 床の格子と軸の目印」)。世界だけを映しているときは、地面が床の役をするためである。
//! モデルを揃えたかで決め、頂点の有無(境界箱)では決めない。頂点が0のモデルを映していても、格子を出して床の位置を見せるためである。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 映しているモデルの有無 {
    ある,
    無い,
}

impl M不変Data for 映しているモデルの有無 {}
impl MValueObject for 映しているモデルの有無 {}
