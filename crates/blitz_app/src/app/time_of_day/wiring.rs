//! 天空配線は天空の見え方を所有し、ゲーム専用の検収の命令を持つ。
//! 段差の走査と距離区分の報告と終了時の観測は、起動引数と描画機会の番号を知るこの側に残す。

mod bake_input;
mod band_decision;
mod exit_observation;
mod scan_override;

use super::step_scan::段差走査;
use crate::app::見え方の描画入力の組み立て::天空の見え方;
pub(crate) use exit_observation::天空の終了時の観測;

pub(in crate::app) struct 天空配線 {
    見え方: 天空の見え方,
    段差走査: Option<段差走査>,
    明示境界を使わないか: bool,
}

impl 天空配線 {
    pub(in crate::app) fn 生成する(見え方: 天空の見え方, 明示境界を使わないか: bool) -> Self {
        Self {
            見え方, 段差走査: None, 明示境界を使わないか
        }
    }

    pub(in crate::app) fn 見え方を借りる(&mut self) -> &mut 天空の見え方 {
        &mut self.見え方
    }
}
