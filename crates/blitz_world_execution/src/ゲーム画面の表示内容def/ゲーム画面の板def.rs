//! @purpose 名前・配置・行を1枚の板の宣言として所有する。

use super::{ゲーム画面の板の名前, ゲーム画面の板の配置, ゲーム画面の行};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ゲーム画面の板 {
    名前: ゲーム画面の板の名前,
    配置: ゲーム画面の板の配置,
    行一覧: Vec<ゲーム画面の行>,
}

impl blitz_design::M不変Data for ゲーム画面の板 {}

impl ゲーム画面の板 {
    /// @explain ホストのUIの識別に使う名前と、配置と行の列を指定する。
    pub fn new(名前: ゲーム画面の板の名前, 配置: ゲーム画面の板の配置, 行一覧: Vec<ゲーム画面の行>) -> Self {
        Self { 名前, 配置, 行一覧 }
    }

    /// @explain 同じ板を描画ごとに識別する名前。
    pub fn 名前(&self) -> &ゲーム画面の板の名前 {
        &self.名前
    }

    pub fn 配置(&self) -> ゲーム画面の板の配置 {
        self.配置
    }

    /// @explain 上から順に描く文字と空きの列。
    pub fn 行一覧(&self) -> &[ゲーム画面の行] {
        &self.行一覧
    }
}
