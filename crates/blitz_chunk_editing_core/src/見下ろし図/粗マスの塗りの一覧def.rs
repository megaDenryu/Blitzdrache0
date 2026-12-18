//! @explain @contract @purpose @coupled @see 見下ろし図の下書きが持つ粗マスの塗りの一覧と、一覧と正本(高さ場・地表材質の重み)の間の2つの計算(粗マスから地形を生成する・高さ場から粗マスを導く)。
//! 計算はブラウザ版の `粗マスから地形を生成する計算.ts` と `高さ場から粗マスを導く計算.ts` と同じ結果にする。外周の格子点は変えない。
//! あわせて、粗マスを塗るコマンドが下書きの塗りの一覧へ新しい塗りを重ねる操作を持つ。重ね方はブラウザ版の `見下ろし図の下書きの管理.ts` の `粗マスを塗る` と同じである。一辺が今と違えば今の塗りを全部捨ててから重ね、同じ位置は後の塗りで置き換え、高さも層も置かない塗りはその位置の塗りを消す。
//! 塗りの順は行を外側、列を内側にした昇順に保ち、同じ塗りの集まりが同じ順になるようにする(保存の形のバイト列が塗った順で変わらないため)。
//! 参照: `_doc/設計/見下ろし図による地形編集.md`「判断4」「判断5」。

use std::collections::HashSet;

use blitz_design::{MValueObject, M不変Data};

use super::粗マスから生成した地形def::粗マスから生成した地形;
use super::粗マスの一辺def::粗マスの一辺;
use super::粗マスの位置def::粗マスの位置;
use super::粗マスの分割def::粗マスの分割;
use super::粗マスの制御点list::粗マスの制御点List;
use super::粗マスの塗りdef::粗マスの塗り;
use super::粗マスの計算の失敗def::粗マスの計算Error;
use crate::地表材質::地表材質の重み;
use crate::高さ場;

/// @explain @contract 粗マスの塗りの一覧とは、見下ろし図の下書きが持つ、粗マスの一辺と、同じ粗マスを重ねない粗マスの塗りlistの組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 粗マスの塗りの一覧 {
    一辺: 粗マスの一辺,
    塗りlist: Vec<粗マスの塗り>,
}

impl M不変Data for 粗マスの塗りの一覧 {}
impl MValueObject for 粗マスの塗りの一覧 {}

impl 粗マスの塗りの一覧 {
    /// @contract 同じ粗マスの塗りが2つ無いことを検査して一覧を作る。
    pub fn try_new(一辺: 粗マスの一辺, 塗りlist: Vec<粗マスの塗り>) -> Result<Self, 粗マスの計算Error> {
        let mut 塗った位置 = HashSet::new();
        if let Some(重なり) = 塗りlist.iter().map(粗マスの塗り::位置).find(|位置| !塗った位置.insert(*位置)) {
            return Err(粗マスの計算Error::同じ粗マスの塗りが2つある { 列: 重なり.列(), 行: 重なり.行() });
        }
        Ok(Self { 一辺, 塗りlist })
    }

    pub fn 一辺(&self) -> 粗マスの一辺 {
        self.一辺
    }

    pub fn 塗りlist(&self) -> &[粗マスの塗り] {
        &self.塗りlist
    }

    /// @explain 新しい下書きの塗りの一覧。一辺は升目8つであり、塗りは無い。
    pub fn empty() -> Self {
        Self {
            一辺: 粗マスの一辺::新しい下書きの一辺(),
            塗りlist: Vec::new(),
        }
    }

    /// @explain 位置の粗マスの塗り。塗っていなければ無い。
    pub fn 位置の塗り(&self, 位置: 粗マスの位置) -> Option<粗マスの塗り> {
        self.塗りlist.iter().find(|塗り| 塗り.位置() == 位置).copied()
    }

    // @explain 指定した一辺のもとで、今の塗りに重ねる塗りlistを重ねた値を返す。
    pub(crate) fn 塗りを重ねた一覧(self, 一辺: 粗マスの一辺, 重ねる塗りlist: &[粗マスの塗り]) -> Self {
        let mut 塗りlist = if 一辺 == self.一辺 { self.塗りlist } else { Vec::new() };
        for 塗り in 重ねる塗りlist {
            塗りlist.retain(|既にある| 既にある.位置() != 塗り.位置());
            if 塗り.高さ().is_some() || 塗り.層().is_some() {
                塗りlist.push(*塗り);
            }
        }
        塗りlist.sort_by_key(|塗り| (塗り.位置().行(), 塗り.位置().列()));
        Self { 一辺, 塗りlist }
    }

    /// @explain 全ての粗マスについて、升内の高さの平均と、重みの平均が最も大きい層を塗りにした一覧を導く。
    pub fn try_from高さ場(一辺: 粗マスの一辺, 高さ場: &高さ場, 重み: &地表材質の重み) -> Result<Self, 粗マスの計算Error> {
        let 分割 = try_寸法を検査して分割する(一辺, 高さ場, 重み)?;
        let 塗りlist = 分割
            .粗マスの位置list()
            .into_iter()
            .zip(分割.calc升内平均(高さ場, 重み))
            .map(|(位置, 平均)| match 粗マスの塗り::try_new(位置, Some(平均.単精度の高さ()), Some(平均.重み().最も重い層())) {
                Ok(塗り) => 塗り,
                Err(失敗) => panic!("有限の高さの平均は粗マスの塗りになるという不変条件が破られた: {失敗}"),
            })
            .collect();
        Ok(Self { 一辺, 塗りlist })
    }

    /// @explain @contract 粗マスの中心を制御点にした双線形の補間で、外周を除く格子点の高さと重みを作り直す。周りの4つの粗マスがどれも塗られていない格子点は変えない。重みは補間の後に合計255へ正規化する。
    pub fn try_地形を生成する(&self, 高さ場: &高さ場, 重み: &地表材質の重み) -> Result<粗マスから生成した地形, 粗マスの計算Error> {
        let 分割 = try_寸法を検査して分割する(self.一辺, 高さ場, 重み)?;
        let 制御点 = 粗マスの制御点List::try_from塗りと升内平均(分割, &self.塗りlist, 分割.calc升内平均(高さ場, 重み))?;
        Ok(制御点.地形を補間して作る(高さ場, 重み))
    }
}

fn try_寸法を検査して分割する(一辺: 粗マスの一辺, 高さ場: &高さ場, 重み: &地表材質の重み) -> Result<粗マスの分割, 粗マスの計算Error> {
    if 高さ場.寸法() != 重み.寸法() {
        return Err(粗マスの計算Error::高さ場と地表材質の重みの寸法が違う);
    }
    粗マスの分割::try_new(高さ場.寸法(), 一辺)
}
