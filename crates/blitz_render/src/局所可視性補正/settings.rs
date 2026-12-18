//! @explain @purpose @contract 局所可視度の焼き上げが要る設定の全体。触れる状態を持たず、担うのは2工程ぶんの設定を1組で運ぶことだけである。
//!
//! 遮蔽とぼかしを1つにまとめるのは、2つが必ず対で選ばれるためである。ぼかしの窓の広さは遮蔽の標本を回す
//! 回転の本数を均せる広さでなければならず、片方だけを差し替えると帯状の模様が残る。

use super::両側ぼかしの設定def::両側ぼかしの設定;
use super::遮蔽の設定def::遮蔽の設定;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 局所可視性の設定 {
    遮蔽: 遮蔽の設定,
    ぼかし: 両側ぼかしの設定,
}

impl 局所可視性の設定 {
    pub fn new(遮蔽: 遮蔽の設定, ぼかし: 両側ぼかしの設定) -> Self {
        Self { 遮蔽, ぼかし }
    }
}

impl Default for 局所可視性の設定 {
    /// @explain 仮置きの初期値。内訳の根拠はそれぞれの設定の側にある。
    fn default() -> Self {
        Self::new(遮蔽の設定::default(), 両側ぼかしの設定::default())
    }
}

impl 局所可視性の設定 {
    pub fn 遮蔽(self) -> 遮蔽の設定 {
        self.遮蔽
    }

    pub fn ぼかし(self) -> 両側ぼかしの設定 {
        self.ぼかし
    }
}
