//! 軸ごとの大きさ: 物のローカルの x・y・z の軸ごとに掛ける、正の有限の倍率の組。動物が選ぶ。既定はどの軸も1倍である。
//! 倍率を単精度で持つのは、描くときとゲームへ渡すときの変換(`blitz_math` の変換の大きさ)が単精度だからである。
//! インスペクターには x・y・z の倍率の欄を3つ出す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{インスペクターの欄, 欄の値, 欄の変更, 欄の数};

use crate::配置情報::欄の値の読み取り::欄の値の読み取り;
use crate::{座標軸, 配置情報の値の生成Error, 配置情報の大きさ, 配置情報の既定の欄, 配置情報の欄の適用Error};

/// 軸ごとの大きさとは、x・y・z の軸ごとの、正の有限の倍率の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 軸ごとの大きさ {
    倍率: [f32; 3], // x・y・z の順
}

impl M不変Data for 軸ごとの大きさ {}
impl MValueObject for 軸ごとの大きさ {}

impl Default for 軸ごとの大きさ {
    fn default() -> Self {
        Self { 倍率: [1.0; 3] }
    }
}

impl 軸ごとの大きさ {
    /// x・y・z の順の倍率から作る。どれかが正の有限値でなければ拒む。保存の形から読むときに使う。
    pub fn try_from倍率の配列(倍率: [f32; 3]) -> Result<Self, 配置情報の値の生成Error> {
        座標軸::全部.into_iter().try_fold(Self::default(), |大きさ, 軸| 大きさ.try_with軸の倍率(軸, 倍率[Self::添字(軸)]))
    }

    /// 軸の倍率を置き換えた大きさ。倍率が正の有限値でなければ拒む。
    pub fn try_with軸の倍率(self, 軸: 座標軸, 倍率: f32) -> Result<Self, 配置情報の値の生成Error> {
        if !倍率.is_finite() || 倍率 <= 0.0 {
            return Err(配置情報の値の生成Error::倍率が正の有限値でない);
        }
        let mut 新しい倍率 = self.倍率;
        新しい倍率[Self::添字(軸)] = 倍率;
        Ok(Self { 倍率: 新しい倍率 })
    }

    /// 軸の倍率。
    pub fn 軸の倍率(&self, 軸: 座標軸) -> f32 {
        self.倍率[Self::添字(軸)]
    }

    /// x・y・z の順の倍率。保存の形へ書くときと、描くときの変換へ渡すときに使う。
    pub fn to倍率の配列(&self) -> [f32; 3] {
        self.倍率
    }

    // 倍率の配列の中の、軸の添字。
    fn 添字(軸: 座標軸) -> usize {
        match 軸 {
            座標軸::X => 0,
            座標軸::Y => 1,
            座標軸::Z => 2,
        }
    }
}

impl 配置情報の大きさ for 軸ごとの大きさ {
    fn to軸ごとの大きさ(&self) -> 軸ごとの大きさ {
        *self
    }

    fn 欄の並び(&self) -> Vec<インスペクターの欄<配置情報の既定の欄>> {
        座標軸::全部
            .into_iter()
            .map(|軸| 配置情報の既定の欄::大きさ(軸).to書き換えられる欄(欄の値::倍率(欄の数::new(f64::from(self.軸の倍率(軸))))))
            .collect()
    }

    fn try_apply欄の変更(&self, 変更: &欄の変更<配置情報の既定の欄>) -> Result<Self, 配置情報の欄の適用Error> {
        let 配置情報の既定の欄::大きさ(軸) = *変更.識別子() else {
            return Err(配置情報の欄の適用Error::欄を持たない);
        };
        Ok(self.try_with軸の倍率(軸, 変更.新しい値().try_to単精度の倍率()?)?)
    }
}
