//! @contract 層6はファイルか編集中のチャンクを変えるたびに、設定と本数を散布のパネルへ渡す。パネルが世界のファイルを持たなくてすむためである。

use blitz_chunk_editing_core::散布の位置の計算::散布の設定;
use blitz_design::{MValueObject, M不変Data};

/// @explain 散布の表示内容とは、散布の設定(ファイルを開いていなければ無い)と、散布の個体の本数の組のことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 散布の表示内容 {
    散布の設定: Option<散布の設定>,
    散布の本数: usize,
}

impl M不変Data for 散布の表示内容 {}
impl MValueObject for 散布の表示内容 {}

impl 散布の表示内容 {
    /// @explain ファイルを開いていないときの表示内容。散布の個体は0であり、散布の設定は無い。
    pub fn 何も開いていない() -> Self {
        Self::default()
    }

    /// @explain ファイルを開いているときの表示内容。編集中のチャンクの散布の設定と散布の個体の本数を持つ。
    pub fn 開いている(設定: 散布の設定, 本数: usize) -> Self {
        Self {
            散布の設定: Some(設定),
            散布の本数: 本数,
        }
    }

    /// @explain 編集中のチャンクの散布の設定。ファイルを開いていなければ無い。
    pub fn 散布の設定(&self) -> Option<散布の設定> {
        self.散布の設定
    }

    /// @explain 編集中のチャンクの散布の個体の本数。
    pub fn 散布の本数(&self) -> usize {
        self.散布の本数
    }
}
