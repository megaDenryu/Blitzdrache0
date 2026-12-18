//! @purpose @explain 粗い格子の頂点をどれだけ下へずらすかの一覧。値は、その頂点に触れるセルの最大正偏差に安全幅を足した量である。
//!
//! 添字は遠景格子の頂点添字である。沈めた高さを求める規則をこの型の中へ置くのは、
//! 「粗い高さから自分の沈みを引く」という同じ式をメッシュの組み立てと隙間の走査が二重に持たないためである。

use blitz_math::メートル;

use super::deviation::セルごとの最大正偏差;
use super::error::遠景のコンパイルError;
use super::grid::遠景格子;
use super::粗い格子点の添字def::粗い格子点の添字;

pub(super) struct 頂点ごとの沈み {
    一覧: Vec<メートル>,
}

impl 頂点ごとの沈み {
    pub(super) fn try_calc(格子: &遠景格子, 偏差: &セルごとの最大正偏差, 安全幅: メートル) -> Result<Self, 遠景のコンパイルError> {
        check安全幅が正の有限値(安全幅)?;
        let mut 一覧 = vec![メートル::new(0.0); 格子.try_頂点数()?];
        let mut セル添字 = 0_usize;
        for 南 in 0..格子.南セル数 {
            for 東 in 0..格子.東セル数 {
                let 値 = 偏差.try_セルの偏差(セル添字)?;
                let 北西 = 粗い格子点の添字::default().with東添字(東).with南添字(南);
                for 頂点 in [北西, 北西.with東添字(東 + 1), 北西.with南添字(南 + 1), 北西.with東添字(東 + 1).with南添字(南 + 1)] {
                    let 添字 = 格子.try_頂点添字(頂点)?;
                    let 場所 = 一覧.get_mut(添字).ok_or(遠景のコンパイルError::格子添字表現不能)?;
                    if 値 > *場所 {
                        *場所 = 値;
                    }
                }
                セル添字 += 1;
            }
        }
        for 値 in &mut 一覧 {
            *値 = *値 + 安全幅;
        }
        Ok(Self { 一覧 })
    }

    pub(super) fn try_頂点の沈み(&self, 添字: usize) -> Result<メートル, 遠景のコンパイルError> {
        self.一覧.get(添字).copied().ok_or(遠景のコンパイルError::格子添字表現不能)
    }

    pub(super) fn try_沈めた高さ(&self, 格子: &遠景格子, 格子点: 粗い格子点の添字) -> Result<メートル, 遠景のコンパイルError> {
        let 沈み = self.try_頂点の沈み(格子.try_頂点添字(格子点)?)?;
        Ok(格子.try_粗い高さ(格子点)? - 沈み)
    }
}

/// @contract 非数と無限を弾く。非数との比較は偽になるため、0より大きい比較と有限の判定の両方を通る値だけが正の有限値である。
fn check安全幅が正の有限値(安全幅: メートル) -> Result<(), 遠景のコンパイルError> {
    let 零 = メートル::new(0.0);
    if 安全幅 > 零 && 安全幅.値().is_finite() {
        Ok(())
    } else {
        Err(遠景のコンパイルError::安全幅不正(安全幅.値()))
    }
}
