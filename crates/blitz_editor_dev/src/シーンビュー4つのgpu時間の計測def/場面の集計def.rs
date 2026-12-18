//! @proof @contract @purpose 場面の集計: 測ったフレームを、共有のベイクを含むかで場面に分け、場面ごとに中央値・95百分位・最大と上限を超えた件数を集計した値。
//!
//! 場面の分け方はレンダラーの標本が持つベイクの印だけで決める。エディターの描画機会の番号で分けると、標本が進行中フレームの数だけ遅れて読み取られるため、別のフレームの標本と取り違える。
//! 95百分位は最近順位法で求める(昇順に並べた件数nの標本のうち、先頭から数えてnの95%を切り上げた番目の値)。

use super::gpu時間のミリ秒def::GPU時間のミリ秒;
use blitz_design::{MValueObject, M不変Data};

/// @explain 場面とは、測ったフレームが共有のベイクを含まないか、共有のベイクをやり直したかの区別のことである。2つは別に報告する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 場面 {
    ベイクを含まないフレーム,
    共有のベイクをやり直したフレーム,
}

impl M不変Data for 場面 {}
impl MValueObject for 場面 {}

impl 場面 {
    pub(super) fn 名前(self) -> &'static str {
        match self {
            Self::ベイクを含まないフレーム => "共有のベイクを含まないフレーム",
            Self::共有のベイクをやり直したフレーム => "共有のベイクをやり直したフレーム",
        }
    }
}

/// @explain 場面の集計とは、1つの場面で測ったフレームの件数と、中央値・95百分位・最大のGPU時間と、1フレームの上限を超えた件数のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 場面の集計 {
    場面: 場面,
    件数: usize,
    中央値: GPU時間のミリ秒,
    九十五百分位: GPU時間のミリ秒,
    最大: GPU時間のミリ秒,
    上限を超えた件数: usize,
}

impl M不変Data for 場面の集計 {}
impl MValueObject for 場面の集計 {}

impl 場面の集計 {
    /// @explain 場面のフレームのGPU時間の列から集計する。1件も無ければ集計しない。
    pub(super) fn from場面の時間list(場面: 場面, mut 時間list: Vec<GPU時間のミリ秒>) -> Option<Self> {
        時間list.sort_by(GPU時間のミリ秒::時間の長さを比べる);
        let 件数 = 時間list.len();
        let 最大 = *時間list.last()?;
        let 後ろ半分の先頭 = *時間list.get(件数 / 2)?;
        let 中央値 = if 件数 % 2 == 1 { 後ろ半分の先頭 } else { (*時間list.get(件数 / 2 - 1)?).中点(後ろ半分の先頭) };
        let 九十五百分位の位置 = 件数.saturating_mul(95).div_ceil(100).saturating_sub(1);
        Some(Self {
            場面,
            件数,
            中央値,
            九十五百分位: *時間list.get(九十五百分位の位置)?,
            最大,
            上限を超えた件数: 時間list.iter().filter(|時間| 時間.上限を超えたか()).count(),
        })
    }

    pub(super) fn 場面(&self) -> 場面 {
        self.場面
    }

    pub(super) fn 上限を超えた件数(&self) -> usize {
        self.上限を超えた件数
    }

    /// @explain 報告の1行。場面の名前・件数・中央値・95百分位・最大・上限を超えた件数を書く。
    pub(super) fn 報告の行(&self) -> String {
        format!(
            "[blitz_editor] シーンビュー4つのGPU時間 場面「{}」: {}フレーム 中央値{:.3}ミリ秒 95百分位{:.3}ミリ秒 最大{:.3}ミリ秒 上限{}ミリ秒を超えたフレーム{}",
            self.場面.名前(),
            self.件数,
            self.中央値.ミリ秒(),
            self.九十五百分位.ミリ秒(),
            self.最大.ミリ秒(),
            GPU時間のミリ秒::一フレームの上限.ミリ秒(),
            self.上限を超えた件数
        )
    }
}
