//! @explain 元の要素の保存の形。頂点・辺・面を、由来の表の番号で指す。

use serde::{Deserialize, Serialize};

use super::辺の両端素データdef::辺の両端素データ;

#[derive(Serialize, Deserialize)]
pub(crate) enum 元の要素素データ {
    /// @explain 頂点。由来の表の頂点の行の番号。
    頂点(u32),
    /// @explain 辺。両端の頂点の行の番号。
    辺(辺の両端素データ),
    /// @explain 面。由来の表の面の行の番号。
    面(u32),
}
