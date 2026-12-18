//! 器官の番号と採番。

use blitz_design::{MValueObject, M不変Data};

/// @explain @purpose 器官の番号とは、配置した場面の中で器官を見分ける、0から数える番号のことである。配置し直すまで変わらないので、描いた図形を取っておく鍵になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 器官の番号 {
    値: u32,
}

impl M不変Data for 器官の番号 {}
impl MValueObject for 器官の番号 {}

impl 器官の番号 {
    pub const fn 値(&self) -> u32 {
        self.値
    }
}

/// @explain 器官の採番とは、場面を配置するあいだ、器官に0から順に番号を振る係のことである。配置が終わると捨てる。
#[derive(Debug, Default)]
pub struct 器官の採番 {
    次の番号: u32,
}

impl 器官の採番 {
    /// @explain 次の番号を振り、数を1つ進める。
    pub(super) fn 番号を振る(&mut self) -> 器官の番号 {
        let 番号 = 器官の番号 { 値: self.次の番号 };
        self.次の番号 += 1;
        番号
    }

    pub const fn 振った数(&self) -> u32 {
        self.次の番号
    }
}
