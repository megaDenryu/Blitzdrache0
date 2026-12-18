//! @explain ワールドへ写した位置を控え、ブラシの当たり判定のたびに参照する。
use crate::見せる位置つきのメッシュdef::見せる位置つきのメッシュ;
use blitz_editor_view::倍精度の位置;
use blitz_math::{ワールド, 位置};

/// @explain ブラシの当たりに使う、有限なワールドの頂点位置の列。
pub struct ワールドの頂点の位置List(pub(super) Vec<倍精度の位置<ワールド>>);

impl ワールドの頂点の位置List {
    /// @explain @contract メッシュの見せる位置を、組のモデルの配置でワールドへ写す。写した位置に有限でないものを含む形にはブラシを当てない。
    pub fn from見せる位置(見せる位置: &見せる位置つきのメッシュ<'_>) -> Option<Self> {
        let ワールド位置list: Vec<位置<ワールド>> = 見せる位置.iterワールド位置().collect();
        ワールド位置list.iter().all(|点| 点.有限か()).then(|| Self(ワールド位置list.into_iter().map(倍精度の位置::from単精度の位置).collect()))
    }
}
