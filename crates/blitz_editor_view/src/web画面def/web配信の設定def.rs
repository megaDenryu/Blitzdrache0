//! @coupled @explain @see Web配信の設定: Web の画面が見せて当てる、Web ゲートウェイの待ち受け範囲。層4はゲートウェイの型を知らないため、層4の語で持ち、層6が `待ち受け範囲の設定` へ変換する。ポート番号はプロジェクトの識別子から層6が決めるため、利用者は選ばない。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」、`_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断7」。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Web配信の待ち受け範囲 {
    このPCだけ,
    同じネットワーク,
}

impl M不変Data for Web配信の待ち受け範囲 {}
impl MValueObject for Web配信の待ち受け範囲 {}

impl Web配信の待ち受け範囲 {
    /// @explain 選択肢に並べる順の全部の範囲。
    pub const 全部: [Self; 2] = [Self::このPCだけ, Self::同じネットワーク];

    pub fn 表示名(self) -> &'static str {
        match self {
            Self::このPCだけ => "このPCだけ",
            Self::同じネットワーク => "同じネットワーク",
        }
    }
}

/// @explain Web配信の設定とは、利用者がパネルで選べる設定である待ち受け範囲のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Web配信の設定 {
    範囲: Web配信の待ち受け範囲,
}

impl M不変Data for Web配信の設定 {}
impl MValueObject for Web配信の設定 {}

impl Web配信の設定 {
    pub fn from範囲(範囲: Web配信の待ち受け範囲) -> Self {
        Self { 範囲 }
    }

    pub fn 範囲(&self) -> Web配信の待ち受け範囲 {
        self.範囲
    }
}
