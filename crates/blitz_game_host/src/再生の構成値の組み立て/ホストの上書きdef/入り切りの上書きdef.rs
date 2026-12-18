//! @explain @contract @purpose 入り切りの上書き。入れるか切るかの2つの状態を持つ働き(ライティング・個体の可視判定など)へのホストの上書きである。
//! 既定でどちらにするかは、この値を読む欄の側が1か所で持つ。多くの欄が同じ型を使うのは、どの欄も既定に従う・入れる・切るの同じ3つから選ぶためである。

/// @explain 入れるか切るかの2つの状態を持つ働きへの上書き。既定は既定に従う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum 入り切りの上書き {
    #[default]
    既定に従う,
    入れる,
    切る,
}

impl 入り切りの上書き {
    // @explain @contract 欄の既定を受けて、働きを入れるかを答える。既定で入れるかは、欄の側の1か所が渡す。
    pub(in crate::再生の構成値の組み立て) fn 入れるか(self, 既定で入れるか: bool) -> bool {
        match self {
            Self::既定に従う => 既定で入れるか,
            Self::入れる => true,
            Self::切る => false,
        }
    }
}
