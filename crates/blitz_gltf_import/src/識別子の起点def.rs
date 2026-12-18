//! @explain 識別子の起点: 取り込み先のプレハブが次に発行する、ゲームオブジェクト・形・画像・材質の識別子。取り込む物に、起点から連番で識別子を当てる(決め12)。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{形の識別子, 材質の識別子, 画像の識別子};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブ};

use crate::取り込みのコマンドの生成Error;

/// @explain 識別子の起点とは、取り込み先のプレハブが次に発行する、ゲームオブジェクト・形・画像・材質の識別子の番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 識別子の起点 {
    ゲームオブジェクト: u32,
    形: u32,
    画像: u32,
    材質: u32,
}

impl M不変Data for 識別子の起点 {}
impl MValueObject for 識別子の起点 {}

impl 識別子の起点 {
    pub(crate) fn fromプレハブ(プレハブ: &プレハブ) -> Self {
        let 全体の値 = プレハブ.モデル全体の値();
        Self {
            ゲームオブジェクト: プレハブ.木().次に発行する識別子().番号(),
            形: プレハブ.形map().次に発行する識別子().番号(),
            画像: 全体の値.名前付きの画像map().次に発行する識別子().番号(),
            材質: 全体の値.材質map().次に発行する識別子().番号(),
        }
    }

    /// @explain 起点から数えて添字番目のゲームオブジェクトの識別子。
    pub(crate) fn try_calcゲームオブジェクトの識別子(&self, 添字: usize) -> Result<ゲームオブジェクトの識別子, 取り込みのコマンドの生成Error> {
        try_calc連番(self.ゲームオブジェクト, 添字, "ゲームオブジェクト").map(ゲームオブジェクトの識別子::from番号)
    }

    /// @explain 起点から数えて添字番目の形の識別子。
    pub(crate) fn try_calc形の識別子(&self, 添字: usize) -> Result<形の識別子, 取り込みのコマンドの生成Error> {
        try_calc連番(self.形, 添字, "形").map(形の識別子::from番号)
    }

    /// @explain 起点から数えて添字番目の画像の識別子。
    pub(crate) fn try_calc画像の識別子(&self, 添字: usize) -> Result<画像の識別子, 取り込みのコマンドの生成Error> {
        try_calc連番(self.画像, 添字, "画像").map(画像の識別子::from番号)
    }

    /// @explain 起点から数えて添字番目の材質の識別子。
    pub(crate) fn try_calc材質の識別子(&self, 添字: usize) -> Result<材質の識別子, 取り込みのコマンドの生成Error> {
        try_calc連番(self.材質, 添字, "材質").map(材質の識別子::from番号)
    }
}

// @contract 起点に添字を足した番号。足した結果が u32 に収まらなければ断る。
fn try_calc連番(起点: u32, 添字: usize, 種類: &'static str) -> Result<u32, 取り込みのコマンドの生成Error> {
    u32::try_from(添字).ok().and_then(|差| 起点.checked_add(差)).ok_or(取り込みのコマンドの生成Error::識別子を発行しきれない { 種類 })
}
