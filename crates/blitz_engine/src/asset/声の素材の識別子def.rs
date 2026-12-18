//! @explain @purpose 声の素材の識別子: 声の素材(会話の1行の音の波形)を指す64ビットの値と、カタログの安定IDの決まり。
//! 焼く側(アセットのコンパイラ)と読む側(動いている世界)が、同じ安定IDの決まりをこの1か所から使う(判断3)。

use super::アセットID;

const 声の素材の安定IDの接頭辞: &str = "voice_";

/// @explain @contract 声の素材の識別子とは、声の素材を指す64ビットの値のことである。カタログの安定IDは、接頭辞 `voice_` に16桁の小文字の16進数を続けたものである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 声の素材の識別子 {
    値: u64,
}

impl 声の素材の識別子 {
    /// @explain 64ビットの値から作る。値の導き方は、導く側が持つ。
    pub fn from値(値: u64) -> Self {
        Self { 値 }
    }

    /// @explain @contract カタログで声の素材を指す安定ID。`voice_` に16桁の小文字の16進数を続ける。
    pub fn toアセットid(&self) -> アセットID {
        アセットID::try_new(&format!("{声の素材の安定IDの接頭辞}{:016x}", self.値)).unwrap_or_else(|失敗| panic!("声の素材の安定IDは接頭辞を含むので空にならない: {失敗}"))
    }
}
