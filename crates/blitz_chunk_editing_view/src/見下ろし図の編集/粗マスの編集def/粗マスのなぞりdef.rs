//! @explain @contract 粗マスのなぞり: 粗マスのモードで左ボタンを押してから離すまでに通った粗マスを、押したときの設定の一辺で重複なしに集めた値と、離したときに選ぶか塗るかの結末。
//! 離したとき、通った粗マスが1つで押した位置から4画素以内なら、その粗マスを選ぶだけにする。そうでなければ、通った粗マスへ設定の塗りを置く「粗マスを塗る」を1つ求める。
//! 高さも層も置かず塗りも消さない設定なら、何も求めない(操作の契約4)。

use blitz_chunk_editing_core::見下ろし図::{粗マスの一辺, 粗マスの位置, 見下ろし図Command};
use blitz_design::{MResult, MValueObject, M不変Data};
use sengen_egui::{図の点, 図形, 縦横の論理画素};

use crate::見下ろし図の編集::見下ろし図の図形def::{矩形の枠の図形, 途中の色};
use crate::見下ろし図の編集::{欄の上の点, 粗マスの格子の寸法, 見下ろし図の表示内容, 見下ろし図の設定};

// @explain 粗マスのなぞりとは、通った粗マスを数える一辺(押したときの設定の一辺)と、通った順に重複なく並べた粗マスと、押した位置の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 粗マスのなぞり {
    一辺: 粗マスの一辺,
    通った粗マス: Vec<粗マスの位置>,
    押した位置: 欄の上の点,
}

impl M不変Data for 粗マスのなぞり {}
impl MValueObject for 粗マスのなぞり {}

// @explain なぞりを離したときのResultとは、押した粗マスを選ぶだけにするか、通った粗マスへ設定の塗りを置くコマンドを求めるか(求めなければ無い)の区別のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) enum なぞりを離したときのResult {
    粗マスを選ぶ(粗マスの位置),
    塗りを求める(Option<見下ろし図Command>),
}

impl M不変Data for なぞりを離したときのResult {}
impl MValueObject for なぞりを離したときのResult {}
impl MResult for なぞりを離したときのResult {}

impl 粗マスのなぞり {
    // @explain 左ボタンを押した位置の粗マスから、一辺で数えてなぞり始める。
    pub(super) fn 押した位置から始める(表示内容: &見下ろし図の表示内容, 一辺: 粗マスの一辺, 位置: 欄の上の点) -> Self {
        let 通った粗マス = 粗マスの格子の寸法::from表示内容と一辺(表示内容, 一辺).and_then(|格子| 格子.図の点の粗マス(位置.図の点())).into_iter().collect();
        Self {
            一辺, 通った粗マス, 押した位置: 位置
        }
    }

    // @explain ポインタが通った粗マスを、まだ通っていなければ足した値。
    pub(super) fn 通った粗マスを足した値(&self, 表示内容: &見下ろし図の表示内容, 点: 図の点) -> Self {
        let mut 通った粗マス = self.通った粗マス.clone();
        if let Some(位置) = 粗マスの格子の寸法::from表示内容と一辺(表示内容, self.一辺).and_then(|格子| 格子.図の点の粗マス(点)).filter(|位置| !通った粗マス.contains(位置)) {
            通った粗マス.push(位置);
        }
        Self { 通った粗マス, ..self.clone() }
    }

    // @explain 左ボタンを離したときの結果。1つの粗マスをクリックしただけなら選び、そうでなければ設定の塗りを求める。
    pub(super) fn 離したときの結果(&self, 表示内容: &見下ろし図の表示内容, 設定: &見下ろし図の設定, 離した欄の点: 縦横の論理画素) -> なぞりを離したときのResult {
        if let [位置] = self.通った粗マス.as_slice()
            && !self.押した位置.離すまでにクリックの上限を超えて動いたか(離した欄の点)
        {
            return なぞりを離したときのResult::粗マスを選ぶ(*位置);
        }
        let 塗りlist: Vec<_> = self.通った粗マス.iter().filter_map(|位置| 設定.通った粗マスの塗り(*位置)).collect();
        let 範囲 = 表示内容.範囲();
        なぞりを離したときのResult::塗りを求める((!塗りlist.is_empty()).then_some(見下ろし図Command::粗マスを塗る { 範囲, 一辺: self.一辺, 塗りlist }))
    }

    // @explain なぞっている途中の粗マスの枠の図形。
    pub(super) fn 図形(&self, 表示内容: &見下ろし図の表示内容) -> Vec<図形> {
        let Some(格子) = 粗マスの格子の寸法::from表示内容と一辺(表示内容, self.一辺) else {
            return Vec::new();
        };
        self.通った粗マス.iter().map(|位置| 矩形の枠の図形(格子.粗マスの矩形(*位置), 途中の色(), 2.0)).collect()
    }
}
