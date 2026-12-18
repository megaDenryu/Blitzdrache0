//! @explain @contract slangcへ渡すシェーダー段。埋め込みシェーダーの対応表が書く静的値の型から導き、表の外では書かない。

#[derive(Clone, Copy)]
pub(super) enum シェーダー段 {
    コンピュート段,
    頂点段,
    画素段,
}

impl シェーダー段 {
    pub(super) fn コンパイラへ渡すシェーダー段の名前(self) -> &'static str {
        match self {
            Self::コンピュート段 => "compute",
            Self::頂点段 => "vertex",
            Self::画素段 => "fragment",
        }
    }
}
