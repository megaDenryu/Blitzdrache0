//! @explain @contract @see 再生の局面: 再生していないか・再生中か・再生中でゲームへの入力を受け取っているかの区別。受け取るのは再生中だけである(説明書「11.6 入力の振り分け」)ため、再生していないのに受け取っている組を型の上で作れない。

use super::押せない理由の文;
use blitz_design::{MValueObject, M不変Data};

/// @proof 再生の局面とは、再生していないか(押せない理由を持つ)、再生中か、再生中でゲームへの入力を受け取っているかのことである。層6が再生の層の状態と読み込み器から求めて渡す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 再生の局面 {
    /// @contract 再生していない。再生を押せない場合だけ、押せない理由を持つ。
    再生していない(Option<押せない理由の文>),
    再生中,
    /// @explain 再生中で、ゲームへの入力を受け取っている。受け取っているあいだ、操作中のパネルは無い。
    再生中で入力を受け取っている,
}

impl M不変Data for 再生の局面 {}
impl MValueObject for 再生の局面 {}

impl 再生の局面 {
    /// @explain 再生中か。入力を受け取っているときも再生中である。
    pub fn 再生中か(&self) -> bool {
        !matches!(self, Self::再生していない(_))
    }

    pub fn 入力を受け取っているか(&self) -> bool {
        matches!(self, Self::再生中で入力を受け取っている)
    }

    /// @explain 再生していないときの、押せない理由。再生中は停止を押せるため理由を持たない。
    pub fn 押せない理由の文(&self) -> Option<&押せない理由の文> {
        match self {
            Self::再生していない(理由) => 理由.as_ref(),
            Self::再生中 | Self::再生中で入力を受け取っている => None,
        }
    }
}

impl Default for 再生の局面 {
    fn default() -> Self {
        Self::再生していない(None)
    }
}
