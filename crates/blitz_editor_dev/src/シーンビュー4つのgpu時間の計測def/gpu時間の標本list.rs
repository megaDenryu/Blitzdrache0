//! @explain GPU時間の標本List: レンダラーが返したフレームのGPU時間の標本を、共有のベイクの印で場面に分けて持ち、場面ごとの集計へ変える。
//!
//! 標本を作る工程は、経過ミリ秒が有限で負でないGPU時間かを確認し、ベイクの印に応じた場面へ振り分ける1か所である。この型は測ったフレームの列を受ける。

use blitz_design::{MValueObject, M不変Data};
use blitz_render::共有のベイクの有無;

use super::gpu時間のミリ秒def::{GPU時間のミリ秒, GPU時間のミリ秒の生成Error};
use super::場面の集計def::{場面, 場面の集計};
use super::測ったフレームdef::測ったフレーム;

/// @explain GPU時間の標本Listとは、測ったフレームのGPU時間を、共有のベイクを含まないフレームと共有のベイクをやり直したフレームに分けて並べたもののことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct GPU時間の標本List {
    ベイクを含まない: Vec<GPU時間のミリ秒>,
    共有のベイクをやり直した: Vec<GPU時間のミリ秒>,
}

impl M不変Data for GPU時間の標本List {}
impl MValueObject for GPU時間の標本List {}

impl GPU時間の標本List {
    /// @explain @contract 測ったフレームの列から作る。どれかの経過ミリ秒が有限でないか負なら、その値で拒む。
    pub(super) fn try_from測ったフレームlist(測ったフレームlist: impl IntoIterator<Item = 測ったフレーム>) -> Result<Self, GPU時間のミリ秒の生成Error> {
        let mut 標本list = Self {
            ベイクを含まない: Vec::new(),
            共有のベイクをやり直した: Vec::new(),
        };
        for フレーム in 測ったフレームlist {
            let 時間 = GPU時間のミリ秒::try_from経過ミリ秒(フレーム.経過ミリ秒())?;
            match フレーム.共有のベイクの有無() {
                共有のベイクの有無::ベイクを含まない => 標本list.ベイクを含まない.push(時間),
                共有のベイクの有無::ベイクを含む => 標本list.共有のベイクをやり直した.push(時間),
            }
        }
        Ok(標本list)
    }

    /// @explain 場面ごとに集計する。標本が無い場面は集計に現れない。
    pub(super) fn into場面ごとの集計(self) -> 場面ごとの集計 {
        let 集計list = [(場面::ベイクを含まないフレーム, self.ベイクを含まない), (場面::共有のベイクをやり直したフレーム, self.共有のベイクをやり直した)]
            .into_iter()
            .filter_map(|(場面, 時間list)| 場面の集計::from場面の時間list(場面, 時間list))
            .collect();
        場面ごとの集計 { 集計list }
    }
}

/// @explain 場面ごとの集計とは、標本のある場面の集計を、ベイクを含まないフレーム・共有のベイクをやり直したフレームの順に並べたもののことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 場面ごとの集計 {
    集計list: Vec<場面の集計>,
}

impl M不変Data for 場面ごとの集計 {}
impl MValueObject for 場面ごとの集計 {}

impl 場面ごとの集計 {
    /// @purpose 共有のベイクを含まないフレームの標本があるか。性能の要求3が測るのはこの場面であり、1件も無ければ何も測っていない。
    pub(super) fn ベイクを含まないフレームがあるか(&self) -> bool {
        self.集計list.iter().any(|集計| 集計.場面() == 場面::ベイクを含まないフレーム)
    }

    /// @explain どの場面にも、1フレームの上限を超えたフレームが無いか。
    pub(super) fn 上限を超えたフレームが無いか(&self) -> bool {
        self.集計list.iter().all(|集計| 集計.上限を超えた件数() == 0)
    }

    /// @explain 場面ごとの報告の行の列。
    pub(super) fn 報告の行list(&self) -> Vec<String> {
        self.集計list.iter().map(場面の集計::報告の行).collect()
    }
}
