//! @explain 骨格の中の骨を指す番号。

/// @explain @purpose 骨の番号とは、エディターの骨の識別子の32ビットの値を、エンジンが中身を解釈せずに持つ番号のことである。
/// エンジンはエディターを知らないので、等しいかと順序だけを比べる。構築後は値が変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 骨の番号(u32);

impl 骨の番号 {
    /// @explain 骨格のベイクと、実行時形式の読み書きが使う境界の生成関数である。
    pub const fn new(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(self) -> u32 {
        self.0
    }
}
