//! Web配信の設定: Web の画面が見せて当てる、Web ゲートウェイの待ち受け範囲とポートの方式と、編集するゲームのプロジェクトフォルダーの組。層4はゲートウェイの型を知らないため、層4の語で持ち、層6が `プロジェクトフォルダーと待ち受けの設定` へ写す。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ディレクトリパス;

use super::web配信のポートdef::Web配信のポートの方式;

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

/// Web配信の設定とは、待ち受け範囲と、ポートの方式と、編集するゲームのプロジェクトフォルダー(選んでいなければ無い)の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Web配信の設定 {
    範囲: Web配信の待ち受け範囲,
    ポートの方式: Web配信のポートの方式,
    プロジェクトフォルダー: Option<絶対ディレクトリパス>, // 選んでいなければ無い
}

impl M不変Data for Web配信の設定 {}
impl MValueObject for Web配信の設定 {}

impl Web配信の設定 {
    /// 待ち受け範囲とポートの方式とプロジェクトフォルダーから作る。
    pub fn new(範囲: Web配信の待ち受け範囲, ポートの方式: Web配信のポートの方式, プロジェクトフォルダー: Option<絶対ディレクトリパス>) -> Self {
        Self {
            範囲, ポートの方式, プロジェクトフォルダー
        }
    }

    /// 待ち受け範囲。
    pub fn 範囲(&self) -> Web配信の待ち受け範囲 {
        self.範囲
    }

    /// ポートの方式。
    pub fn ポートの方式(&self) -> Web配信のポートの方式 {
        self.ポートの方式
    }

    /// プロジェクトフォルダー。選んでいなければ無い。
    pub fn プロジェクトフォルダー(&self) -> Option<&絶対ディレクトリパス> {
        self.プロジェクトフォルダー.as_ref()
    }
}
