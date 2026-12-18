//! @explain @purpose @coupled @see 散布の個体の型契約。チャンクの編集資源であり、エディターが散布の設定から確定させた植生1本を、
//! チャンク中心を原点とする水平位置と安定識別子で表す。
//!
//! 高さ・向き・大きさを持たないのは、この3つを焼く側が導くためである。高さは高さ格子の面から、
//! 向きと大きさは安定識別子から導く(参照: `_doc/計画/エディターからゲームまでの統合の作戦.md`「段F」)。

use serde::{Deserialize, Serialize};

use super::数値の確認::check有限であること;
use super::検証error::資源の確認Error;

/// @proof 散布の個体とは、散布の設定から編集モデルが確定させた植生1本を置く先のことである。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 散布の個体 {
    pub 安定識別子: String,
    pub チャンク中心からの東メートル: f64,
    pub チャンク中心からの南メートル: f64,
}

impl 散布の個体 {
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        if self.安定識別子.trim().is_empty() {
            return Err(資源の確認Error::識別子が空);
        }
        check有限であること("散布の個体.チャンク中心からの東メートル", self.チャンク中心からの東メートル)?;
        check有限であること("散布の個体.チャンク中心からの南メートル", self.チャンク中心からの南メートル)?;
        Ok(())
    }
}
