//! @explain 骨格のアニメーションクリップを指す番号。

/// @explain @purpose クリップの番号とは、エディターのアニメーションクリップの識別子の32ビットの値を、エンジンが中身を解釈せずに持つ番号のことである。
/// クリップの名前は変えられるが識別子は変わらないので、クリップを指すのはこの番号である。等しいかと順序だけを比べる。構築後は値が変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct クリップの番号(u32);

impl クリップの番号 {
    /// @explain 骨格のベイクと、実行時形式の読み書きが使う境界の生成関数である。
    pub const fn new(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(self) -> u32 {
        self.0
    }
}
