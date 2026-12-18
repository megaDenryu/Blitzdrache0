//! @explain ストリーミング統合の検収の判定。実行どうしの数を突き合わせる比較そのものをここが所有し、
//! 何と何を突き合わせるかは2つの子が持つ。`lifecycle`は束の出入りと解除後の残留を、`invariance`は
//! 詳細段と可視の変動が資源を動かさないことと各実行が満たすべき上限を見る。

#[path = "judgment/invariance.rs"]
mod invariance;
#[path = "judgment/lifecycle.rs"]
mod lifecycle;

pub(super) use invariance::{check可視の変動が資源を動かさないこと, check実行ごとの上限, check詳細段が実際に変わること};
pub(super) use lifecycle::{check束が出入りすること, check残留がないこと};

use crate::acceptance::{判定Error, 判定の名前};

fn check実行どうしで同じ数であること(項目名: &str, 左の名: &str, 左: u64, 右の名: &str, 右: u64) -> Result<(), 判定Error> {
    let 判定名 = 判定の名前::from組み立てた文字列(format!("{左の名}の実行の{項目名}({右の名}の実行と一致するはずである)"));
    判定名.check一致(左, 右)
}

fn check実行の項目の値が0であること(項目名: &str, 実行名: &str, 実測: u64) -> Result<(), 判定Error> {
    判定の名前::from組み立てた文字列(format!("{実行名}の実行の{項目名}")).check一致(実測, 0)
}
