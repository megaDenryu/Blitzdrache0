//! @explain @purpose @rejected @see 鳴らしている声: 鳴らしている波形と、その中の今の位置。出口の1組ぶんの値を線形補間で作って書き、1組ぶん進む(判断7)。
//! 位置は、波形の組の番号と、出口の毎秒の標本の数を分母にした端数の整数で持つ。浮動小数で位置を足し続けると誤差がたまるため、整数で進める。

use blitz_design::M不変Data;

use super::補間した1組def::補間した1組;
use crate::{音の出口の形, 音の波形};

/// @explain 声の再生状態とは、鳴らしている声が出口の1組を書いた後に、まだ再生中か、波形の終わりを過ぎて鳴り終えたかの区分のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 声の再生状態 {
    再生中,
    鳴り終えた,
}

impl M不変Data for 声の再生状態 {}

/// @explain 鳴らしている声とは、鳴らしている音の波形と、その波形の中で次に読む位置の組のことである。
#[derive(Debug)]
pub(super) struct 鳴らしている声 {
    波形: 音の波形,
    組の番号: usize, // 次に読む、波形の1組(全部のチャンネルの標本を1つずつ)の番号
    端数: u32,       // 組の番号からの進みを、出口の標本化周波数を分母にして表した分子
}

impl 鳴らしている声 {
    pub(super) fn new(波形: 音の波形) -> Self {
        Self { 波形, 組の番号: 0, 端数: 0 }
    }

    /// @explain 出口の1組へ値を書き、1組ぶん進む。波形の終わりを過ぎていたら無音を書いて鳴り終えたを返す。
    pub(super) fn 次の1組を書き込む<T: Copy>(&mut self, 出口の1組: &mut [T], 出口の形: 音の出口の形, 変換: fn(f64) -> T) -> 声の再生状態 {
        let Some(値) = self.calc現在の1組(出口の形) else {
            出口の1組.fill(変換(0.0));
            return 声の再生状態::鳴り終えた;
        };
        let 出口のチャンネルの数 = 出口の1組.len();
        for (添字, 標本) in 出口の1組.iter_mut().enumerate() {
            *標本 = 変換(値.calc出口のチャンネルの値(添字, 出口のチャンネルの数));
        }
        self.step出口の1組(出口の形);
        声の再生状態::再生中
    }

    // @explain @contract 今の組と次の組の間を、端数の割合で線形補間する。次の組が無い最後の組は、今の組の値のままにする。終わりを過ぎていたら None。
    fn calc現在の1組(&self, 出口の形: 音の出口の形) -> Option<補間した1組> {
        let 標本列 = self.波形.標本列();
        let 幅 = usize::from(self.波形.チャンネルの数().数());
        let 先頭 = self.組の番号.checked_mul(幅)?;
        let 次の先頭 = 先頭.checked_add(幅)?;
        let 今の組 = 標本列.get(先頭..次の先頭)?;
        let 次の組 = 次の先頭.checked_add(幅).and_then(|終わり| 標本列.get(次の先頭..終わり)).unwrap_or(今の組);
        let 重み = f64::from(self.端数) / f64::from(出口の形.標本化周波数().毎秒の標本の数());
        Some(補間した1組::calc線形補間(今の組, 次の組, 重み, self.波形.チャンネルの数()))
    }

    // @explain 出口の1組は、波形の上では「波形の毎秒の標本の数 / 出口の毎秒の標本の数」組ぶんに当たる。端数にこの分子を足し、分母を超えたぶんだけ組の番号を進める。
    fn step出口の1組(&mut self, 出口の形: 音の出口の形) {
        let 分母 = 出口の形.標本化周波数().毎秒の標本の数();
        let 足した端数 = self.端数.saturating_add(self.波形.標本化周波数().毎秒の標本の数());
        let (Some(進む組の数), Some(残りの端数)) = (足した端数.checked_div(分母), 足した端数.checked_rem(分母)) else {
            return;
        };
        self.組の番号 = self.組の番号.saturating_add(usize::try_from(進む組の数).unwrap_or(usize::MAX));
        self.端数 = 残りの端数;
    }
}
