//! @explain スキンウェイトの塗り方: ブラシで選んだ骨の重みを、量を足して変えるか、量へ置き換えるか。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract スキンウェイトの塗り方とは、ブラシで選んだ骨の重みを、塗る量でどう変えるかのことである。どちらの塗り方でも、ほかの骨の重みを比で伸び縮みさせて、和を1に保つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum スキンウェイトの塗り方 {
    /// @explain 選んだ骨の重みに量を足し、ほかの骨の重みを比で縮める。
    塗り足す,
    /// @explain 選んだ骨の重みを量にし、ほかの骨の重みを比で伸び縮みさせる。
    置き換える,
}

impl M不変Data for スキンウェイトの塗り方 {}
impl MValueObject for スキンウェイトの塗り方 {}
