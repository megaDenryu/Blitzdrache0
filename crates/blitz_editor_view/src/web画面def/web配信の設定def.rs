//! Web配信の設定: Web の画面が見せて当てる、Web ゲートウェイの待ち受け範囲。層4はゲートウェイの型を知らないため、層4の語で持ち、層6が `プロジェクトフォルダーと待ち受けの設定` へ写す。ポート番号はプロジェクトの識別子から層6が決めるため、利用者は選ばない。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」、`_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断7」。

use blitz_design::{MValueObject, M不変Data};

/// Web配信の待ち受け範囲とは、ゲートウェイへ届く機器の範囲が、このPCだけか同じネットワークかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Web配信の待ち受け範囲 {
    /// このPCのブラウザだけが届く。
    このPCだけ,
    /// 同じネットワークの機器が届く。
    同じネットワーク,
}

impl M不変Data for Web配信の待ち受け範囲 {}
impl MValueObject for Web配信の待ち受け範囲 {}

impl Web配信の待ち受け範囲 {
    /// 選択肢に並べる順の全部の範囲。
    pub const 全部: [Self; 2] = [Self::このPCだけ, Self::同じネットワーク];

    /// 選択肢と今効いている待ち受けの文に出す名前。
    pub fn 表示名(self) -> &'static str {
        match self {
            Self::このPCだけ => "このPCだけ",
            Self::同じネットワーク => "同じネットワーク",
        }
    }
}

/// Web配信の設定とは、利用者がパネルで選べる設定である待ち受け範囲のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Web配信の設定 {
    範囲: Web配信の待ち受け範囲,
}

impl M不変Data for Web配信の設定 {}
impl MValueObject for Web配信の設定 {}

impl Web配信の設定 {
    /// 待ち受け範囲から作る。
    pub fn new(範囲: Web配信の待ち受け範囲) -> Self {
        Self { 範囲 }
    }

    /// 待ち受け範囲。
    pub fn 範囲(&self) -> Web配信の待ち受け範囲 {
        self.範囲
    }
}
