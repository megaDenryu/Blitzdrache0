//! @purpose @explain 建物と散布の表示内容: 編集対象の設定の「置いた建物」と「植生散布」のパネルが出す、編集中のチャンクの建物の件数・散布の設定・散布の個体の本数の組。
//! パネルはファイルと建物の表示を持たないため、層6がファイルか編集中のチャンクを変えるたびに、この値をパネルへ渡す(`建物と散布のパネルの変更::表示内容を受けた`)。建物を選んでいるかは持たず、パネルの持ち主が選択から渡す。
//! 選んでいる建物の名前と位置と向きは、インスペクターの配置情報の既定の欄が出すため、この値は持たない。
//! 件数と本数は同じ整数であるため、位置の引数で作らず、何も開いていない表示内容から名前の付いたメソッドで1つずつ置き換えて作る。

use blitz_chunk_editing_core::散布の位置の計算::散布の設定;
use blitz_design::{MValueObject, M不変Data};

/// @explain 建物と散布の表示内容とは、編集中のチャンクの建物の件数と、散布の設定(ファイルを開いていなければ無い)と、散布の個体の本数の組のことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 建物と散布の表示内容 {
    建物の件数: usize,
    散布の設定: Option<散布の設定>,
    散布の本数: usize,
}

impl M不変Data for 建物と散布の表示内容 {}
impl MValueObject for 建物と散布の表示内容 {}

impl 建物と散布の表示内容 {
    /// @explain ファイルを開いていないときの表示内容。建物も散布の個体も0であり、散布の設定は無い。
    pub fn 何も開いていない() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with建物の件数(self, 件数: usize) -> Self {
        Self { 建物の件数: 件数, ..self }
    }

    #[must_use]
    pub fn with散布(self, 設定: 散布の設定, 本数: usize) -> Self {
        Self {
            散布の設定: Some(設定),
            散布の本数: 本数,
            ..self
        }
    }

    /// @explain 編集中のチャンクの建物の件数。
    pub fn 建物の件数(&self) -> usize {
        self.建物の件数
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
