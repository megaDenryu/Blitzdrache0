//! @external @explain 掌の向き: 頂点の接線が、法線と接線から従法線をどちらの向きに取るかの区別。glTF の接線の w 成分(+1か-1)にあたる。

/// @external @explain 右手は w = +1、左手は w = -1 にあたる。従法線は「法線と接線の外積に、この符号を掛けたもの」である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 従法線の向きKind {
    右手,
    左手,
}

impl 従法線の向きKind {
    /// @explain 従法線へ掛ける符号。GPU へ渡す頂点と実行時形式の接線の w 成分になる。
    pub fn 符号(&self) -> f32 {
        match self {
            Self::右手 => 1.0,
            Self::左手 => -1.0,
        }
    }
}
