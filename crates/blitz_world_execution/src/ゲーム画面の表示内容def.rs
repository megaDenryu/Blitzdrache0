//! @purpose @contract ゲームが宣言する板の列。数値による描き方はホスト側に置き、ゲームの状態の型を含めない。

#[path = "ゲーム画面の表示内容def/ゲーム画面の板def.rs"]
mod ゲーム画面の板def;
#[path = "ゲーム画面の表示内容def/ゲーム画面の板の名前def.rs"]
mod ゲーム画面の板の名前def;
#[path = "ゲーム画面の表示内容def/ゲーム画面の板の配置def.rs"]
mod ゲーム画面の板の配置def;
#[path = "ゲーム画面の表示内容def/ゲーム画面の行def.rs"]
mod ゲーム画面の行def;

pub use ゲーム画面の板def::ゲーム画面の板;
pub use ゲーム画面の板の名前def::ゲーム画面の板の名前;
pub use ゲーム画面の板の配置def::ゲーム画面の板の配置;
pub use ゲーム画面の行def::ゲーム画面の行;

/// @explain その描画で画面へ重ねる、ゲームが宣言した板の列。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ゲーム画面の表示内容 {
    板一覧: Vec<ゲーム画面の板>,
}

impl blitz_design::M不変Data for ゲーム画面の表示内容 {}

impl ゲーム画面の表示内容 {
    /// @explain 指定の順で重ねる板の列から、画面の表示内容を作る。
    pub fn from板一覧(板一覧: Vec<ゲーム画面の板>) -> Self {
        Self { 板一覧 }
    }

    /// @explain ゲームが指定した順で重ねる板の列。
    pub fn 板一覧(&self) -> &[ゲーム画面の板] {
        &self.板一覧
    }
}
