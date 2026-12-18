//! @explain 取っ手の画素の検索Error: 台本が指す軸の取っ手の位置を、編集の状態の観測から見つけられなかった理由。

use blitz_editor_core::座標軸;
use thiserror::Error;

/// @explain 取っ手の画素の検索Errorとは、エディターが取っ手の位置を観測として渡していないか、指した軸の取っ手が表示中のギズモに無いことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum 取っ手の画素の検索Error {
    #[error("エディターがギズモの取っ手の位置を観測として渡していない")]
    観測が無い,
    #[error("{0:?}の取っ手は表示中のギズモに無い(ギズモを出していないか、今の操作の種類に無い軸である)")]
    取っ手が出ていない(座標軸),
}
