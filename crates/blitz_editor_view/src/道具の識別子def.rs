//! @explain @purpose @see 道具の識別子: エディターに登録した編集の道具を1つ見分ける名前。編集モードはこの値で表す。
//!
//! 編集モードを閉じた列挙にしないのは、道具を足すたびに列挙と、それを網羅する全部の match を書き換えることになるためである(判断21)。
//! 識別子の名前は、ツールバーのモードのボタンと「道具」のメニューの行にそのまま出す名前でもある。名前を表示の言葉と別に持たないのは、今の道具がどれも、利用者に見せる名前で見分けられるためである。
//! 選択の道具の識別子だけは、どのエディターの道具の画面でも同じ意味(左クリックで手前のものを選ぶ)を持つため、層4がこの型の定数として持つ。ほかの道具の識別子は、その道具の画面が定数として持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断21」。

use blitz_design::{MValueObject, M不変Data};

/// @explain 道具の識別子とは、エディターに登録した編集の道具を1つ見分ける、利用者に見せる道具の名前のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 道具の識別子 {
    名前: &'static str,
}

impl M不変Data for 道具の識別子 {}
impl MValueObject for 道具の識別子 {}

impl 道具の識別子 {
    /// @explain 選択の道具。左クリックで、登録した全部の道具に当たりを問い合わせ、光線の始点にいちばん近いものを選ぶ。
    pub const 選択: Self = Self::new("選択");

    /// @explain 道具の名前から作る。名前はツールバーのボタンと「道具」のメニューの行に出す。
    pub const fn new(名前: &'static str) -> Self {
        Self { 名前 }
    }

    /// @explain ツールバーのボタンと「道具」のメニューの行に出す名前。
    pub fn 表示名(self) -> &'static str {
        self.名前
    }
}

impl std::fmt::Display for 道具の識別子 {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        書き先.write_str(self.名前)
    }
}
