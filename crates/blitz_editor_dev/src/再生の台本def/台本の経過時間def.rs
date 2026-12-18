//! @explain 台本の経過時間: 台本の行に書いた、最初の描画を終えた時刻からの経過時間。行を実行するかを、本体が描画を終えた材料で渡す時刻からの経過と比べて決める。

use std::time::Duration;

use blitz_design::{MValueObject, M不変Data};

/// @explain 台本の経過時間とは、台本の行に書いた、エディターが最初の描画を終えた時刻から数えた時間のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 台本の経過時間(Duration);

impl M不変Data for 台本の経過時間 {}
impl MValueObject for 台本の経過時間 {}

impl 台本の経過時間 {
    /// @explain @contract 台本の行に書かれた秒数の語を読む。0以上の有限の数として読めなければ None を返す。
    pub(super) fn parse秒の語(秒の語: &str) -> Option<Self> {
        let 秒 = 秒の語.parse::<f64>().ok()?;
        Duration::try_from_secs_f64(秒).ok().map(Self)
    }

    /// @explain 最初の描画からの経過が、この時間に達しているか。
    pub(super) fn この時間に達したか(self, 最初の描画からの経過: Duration) -> bool {
        self.0 <= 最初の描画からの経過
    }
}
