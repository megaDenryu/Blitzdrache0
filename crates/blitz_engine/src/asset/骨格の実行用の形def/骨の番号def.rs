//! 骨格の中の骨を指す番号。

/// 骨の番号とは、エディターの骨の識別子の32ビットの値を、エンジンが中身を解かずに持つ番号のことである。
/// エンジンはエディターを知らないので、等しいかと順だけを比べる。構築後は値が変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 骨の番号(u32);

impl 骨の番号 {
    /// 骨のベイクと、形式の読み書きが使う境界の口である。
    pub const fn new(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(self) -> u32 {
        self.0
    }
}
