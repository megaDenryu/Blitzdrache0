//! 共有される由来を何度もたどらないように、層をまたぐ前後の識別子を対で覚える。
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{層の識別子, 面の識別子, 頂点の識別子};

#[derive(Default)]
pub(crate) struct 当て先の書き換え<'層> {
    pub(super) 層list: &'層 [層の識別子],
    pub(super) 頂点map: 識別子を鍵にするMap<頂点の識別子, 頂点の識別子>,
    pub(super) 面map: 識別子を鍵にするMap<面の識別子, 面の識別子>,
}
