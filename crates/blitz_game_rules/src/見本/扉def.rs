//! @explain 扉: 見本のゲームの物の型。欄の種類のうち、自分の値(必須の欄と任意の欄)・入れ子のゲームの物・エディターで結ぶ参照を持つ。

use blitz_component_behavior::ゲームの物のハンドル;
use blitz_design::M不変Data;
use blitz_game_derive::ゲームの物の型;

use super::{スイッチ, 取っ手, 扉の動き, 札};

#[derive(Debug, Clone, ゲームの物の型)]
#[不変の識別子("見本/扉")]
pub struct 扉 {
    動き: 扉の動き,
    札: Option<札>,
    #[入れ子]
    取っ手: ゲームの物のハンドル<取っ手>,
    #[エディターで結ぶ]
    開けるスイッチ: Option<ゲームの物のハンドル<スイッチ>>,
}

impl M不変Data for 扉 {}

impl 扉 {
    pub fn 動き(&self) -> &扉の動き {
        &self.動き
    }

    /// @explain 扉に付けた札。付いていなければ None を返す。
    pub fn 札(&self) -> Option<&札> {
        self.札.as_ref()
    }

    pub fn 取っ手(&self) -> ゲームの物のハンドル<取っ手> {
        self.取っ手
    }

    /// @explain エディターで結んだ、扉を開けるスイッチ。結んでいなければ None を返す。
    pub fn 開けるスイッチ(&self) -> Option<ゲームの物のハンドル<スイッチ>> {
        self.開けるスイッチ
    }
}
