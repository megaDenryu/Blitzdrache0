//! @explain 見せる欄を利用者が書き換えられるかの選択肢。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 見せる欄の書き換えの可否Kind {
    書き換えられる,
    /// @contract 値を読むだけで、書き込みの命令は断られる。
    読むだけ,
}

impl blitz_design::M不変Data for 見せる欄の書き換えの可否Kind {}
impl blitz_design::MValueObject for 見せる欄の書き換えの可否Kind {}
