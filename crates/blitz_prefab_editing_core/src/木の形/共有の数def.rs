//! @proof @explain @see 共有の数: 形1つを指すゲームオブジェクトの数。木の一覧が出す共有の数の表示と、形をこのゲームオブジェクトだけのものにするコマンドの確認が使う。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract 共有の数とは、同じ形を指すゲームオブジェクトの数のことである。1つのゲームオブジェクトが同じ形を複数のコンポーネントで指しても、1と数える。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 共有の数(usize);

impl M不変Data for 共有の数 {}
impl MValueObject for 共有の数 {}

impl 共有の数 {
    // @explain @contract 数から作る。数えた木の読み出しだけが作る。
    pub(crate) const fn from数(数: usize) -> Self {
        Self(数)
    }

    pub const fn 数(&self) -> usize {
        self.0
    }

    /// @explain @coupled 2つ以上のゲームオブジェクトが同じ形を指しているか。画面が共有の数を出す条件と、形をこのゲームオブジェクトだけのものにするコマンドが通る条件である。
    pub const fn 共有しているか(&self) -> bool {
        self.0 >= 2
    }
}
