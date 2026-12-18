//! @purpose 倍精度の区間: 下限と上限で挟まれた閉じた範囲を倍精度で持つ値。升目ごとの頂点の高さの範囲・光線が通る水平の広がり・光線の上の距離の区間に使う。

use blitz_design::{MValueObject, M不変Data};

/// @proof 倍精度の区間とは、下限と上限(下限は上限以下)で挟まれた閉じた範囲の、倍精度の2つの端のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 倍精度の区間 {
    下限: f64,
    上限: f64,
}

impl M不変Data for 倍精度の区間 {}
impl MValueObject for 倍精度の区間 {}

impl 倍精度の区間 {
    /// @contract 2つの値を端とする区間。どちらが小さくてもよい。
    pub(super) fn from二つの値(一方: f64, 他方: f64) -> Self {
        Self {
            下限: 一方.min(他方), 上限: 一方.max(他方)
        }
    }

    pub(super) fn 下限(self) -> f64 {
        self.下限
    }

    pub(super) fn 上限(self) -> f64 {
        self.上限
    }

    pub(super) fn 値を含むまで広げた区間(self, 値: f64) -> Self {
        Self::from二つの値(self.下限.min(値), self.上限.max(値))
    }

    /// @explain @contract 両端を余裕だけ外へ動かした区間。余裕が負なら内へ動かし、その結果として下限と上限が入れ替わったら入れ替えた区間にする。
    pub(super) fn 余裕を足した区間(self, 余裕: f64) -> Self {
        Self::from二つの値(self.下限 - 余裕, self.上限 + 余裕)
    }

    /// @contract @purpose 両端を正の除数で割った区間。長さの区間を升目の一辺を単位にした区間へ写すために使う。
    pub(super) fn 両端を割った区間(self, 除数: f64) -> Self {
        Self::from二つの値(self.下限 / 除数, self.上限 / 除数)
    }

    pub(super) fn 重なるか(self, 相手: Self) -> bool {
        self.下限 <= 相手.上限 && 相手.下限 <= self.上限
    }

    /// @explain 相手の区間と共有する部分。共有しなければ無い。
    pub(super) fn 重なる部分(self, 相手: Self) -> Option<Self> {
        self.重なるか(相手).then(|| Self::from二つの値(self.下限.max(相手.下限), self.上限.min(相手.上限)))
    }

    /// @explain @contract 始めの値から距離1あたり変化の量だけ変わる値が、この区間の中にある距離の区間。変化が0で始めの値が区間の外なら無い。
    /// 変化が0で始めの値が区間の中なら、どの距離でも中にあるため、負の無限大から正の無限大までの区間になる。
    pub(super) fn 動く値が中にある距離の区間(self, 始めの値: f64, 距離あたりの変化: f64) -> Option<Self> {
        if 距離あたりの変化 == 0.0 {
            let 中にある = self.下限 <= 始めの値 && 始めの値 <= self.上限;
            return 中にある.then(|| Self::from二つの値(f64::NEG_INFINITY, f64::INFINITY));
        }
        let 下限に着く距離 = (self.下限 - 始めの値) / 距離あたりの変化;
        let 上限に着く距離 = (self.上限 - 始めの値) / 距離あたりの変化;
        Some(Self::from二つの値(下限に着く距離, 上限に着く距離))
    }
}
