//! ワールドへ写した位置を控え、ブラシの当たり判定のたびに参照する。
use crate::モデルの配置::to倍精度のモデルのワールド位置;
use crate::見せる位置つきのメッシュdef::見せる位置つきのメッシュ;
use blitz_editor_view::倍精度の位置;
use blitz_math::ワールド;

/// ブラシの当たりに使う、有限なワールドの頂点位置の列。
pub struct ワールドの頂点の位置List(pub(super) Vec<倍精度の位置<ワールド>>);

impl ワールドの頂点の位置List {
    /// メッシュの見せる位置をワールドへ写す。有限でない位置を含む形にはブラシを当てない。
    pub fn from見せる位置(位置: &見せる位置つきのメッシュ<'_>) -> Option<Self> {
        let 位置list = 位置.位置list();
        位置list.iter().all(|点| 点.有限か()).then(|| Self(位置list.iter().copied().map(to倍精度のモデルのワールド位置).collect()))
    }
}
