//! @purpose 共有される由来を何度もたどらないように、層をまたぐ前後の識別子を対で覚える。
use super::またいだ鏡像の層def::またいだ鏡像の層;
use super::像を剥がした要素def::像を剥がした要素;
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{面の識別子, 頂点の識別子};

#[derive(Default)]
pub(crate) struct 当て先の書き換え<'層> {
    pub(super) 層list: &'層 [またいだ鏡像の層<'層>],
    pub(super) 頂点map: 識別子を鍵にするMap<頂点の識別子, 像を剥がした要素<'層, 頂点の識別子>>,
    pub(super) 面map: 識別子を鍵にするMap<面の識別子, 像を剥がした要素<'層, 面の識別子>>,
}
