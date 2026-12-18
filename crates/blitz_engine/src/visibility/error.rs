//! @explain @contract @purpose 可視判定の材料を組み立てるときの型付きエラー。
//! `影の視距離が正の有限値でない`が拒むのは、0以下だと影を落とす個体を1体も持たなくなり、非有限だと比較の意味を成さなくなるためである。

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 可視判定材料の生成Error {
    個体数過大 { 個体数: usize }, // 添字はu32でGPUへ渡るため、収まらない群は材料にできない
    影の視距離が正の有限値でない, // 影の視距離は正の有限でなければならない
    個体境界球の半径が非有限,     // 極端に大きい変換で写した半径は、有限の範囲に収まらないため球にできない
}

impl fmt::Display for 可視判定材料の生成Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::個体数過大 { 個体数 } => write!(formatter, "群の個体数{個体数}が可視IDのu32に収まらない"),
            Self::影の視距離が正の有限値でない => write!(formatter, "影の視距離が正の有限でない"),
            Self::個体境界球の半径が非有限 => write!(formatter, "写した個体境界球の半径が有限でない"),
        }
    }
}

impl std::error::Error for 可視判定材料の生成Error {}
