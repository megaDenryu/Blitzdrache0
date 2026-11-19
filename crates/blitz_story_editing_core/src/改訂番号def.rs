//! 物語帳の保存の通し番号。

use blitz_design::{MValueObject, M不変Data};

/// 改訂番号とは、移植元の保存の楽観ロックの通し番号のことである。この道具は保存の内容から読み、変えずに書き戻す。編集ファイルの照合には使わない。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct 改訂番号 {
    通し番号: u32,
}

impl M不変Data for 改訂番号 {}
impl MValueObject for 改訂番号 {}

impl 改訂番号 {
    /// 通し番号から改訂番号を作る。
    pub fn new(通し番号: u32) -> Self {
        Self { 通し番号 }
    }

    /// 通し番号。
    pub fn 通し番号(&self) -> u32 {
        self.通し番号
    }
}
