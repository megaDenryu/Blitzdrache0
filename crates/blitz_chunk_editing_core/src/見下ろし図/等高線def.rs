//! 見下ろし図に描く等高線。線上の高さがその値であるという拘束を表す折れ線である。
//! 参照: `_doc/計画/ユビキタス言語/エディター/ゲーム開発用エディター/確定した語.md`「等高線」、`_doc/設計/ネイティブ版エディター基盤.md`「見下ろし図の約束」。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use super::倍精度の平面の位置def::倍精度の平面の位置;
use crate::チャンク中心から測った水平の位置;

/// 等高線の形とは、等高線の最後の頂点から最初の頂点へ戻る線を持つかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 等高線の形 {
    /// 最後の頂点で終わる線。
    開いた線,
    /// 最後の頂点から最初の頂点へ戻る線。拘束の計算は頂点が3つ以上のときだけ戻りの線分を使う。
    閉じた線,
}

impl M不変Data for 等高線の形 {}
impl MValueObject for 等高線の形 {}

/// 等高線とは、見下ろし図に描く1つの高さを持つ折れ線のことであり、線上の高さがその値であるという拘束を表す。頂点は1つ以上あり、高さは有限である。
#[derive(Debug, Clone, PartialEq)]
pub struct 等高線 {
    高さ: メートル,
    頂点list: Vec<チャンク中心から測った水平の位置>,
    形: 等高線の形,
}

impl M不変Data for 等高線 {}
impl MValueObject for 等高線 {}

impl 等高線 {
    /// 高さが有限で、頂点が1つ以上あることを確かめて等高線を作る。
    pub fn try_new(高さ: メートル, 頂点list: Vec<チャンク中心から測った水平の位置>, 形: 等高線の形) -> Result<Self, 等高線の生成Error> {
        if !高さ.値().is_finite() {
            return Err(等高線の生成Error::高さが有限でない { 高さ });
        }
        if 頂点list.is_empty() {
            return Err(等高線の生成Error::頂点が無い);
        }
        Ok(Self { 高さ, 頂点list, 形 })
    }

    /// 線上の高さ。
    pub fn 高さ(&self) -> メートル {
        self.高さ
    }

    /// 頂点を線の順に並べたもの。
    pub fn 頂点list(&self) -> &[チャンク中心から測った水平の位置] {
        &self.頂点list
    }

    /// 開いた線か閉じた線か。
    pub fn 形(&self) -> 等高線の形 {
        self.形
    }

    // 拘束を格子へ写すために標本する位置list。各線分(頂点が3つ以上の閉じた線は戻りの線分を含む)を刻み以下の間隔で両端を含めて標本し、頂点が1つの線はその頂点だけを返す。
    pub(crate) fn 拘束を標本する位置list(&self, 刻み: f64) -> Vec<倍精度の平面の位置> {
        let 頂点: Vec<倍精度の平面の位置> = self.頂点list.iter().map(|位置| 倍精度の平面の位置::from水平の位置(*位置)).collect();
        if let [唯一の頂点] = 頂点.as_slice() {
            return vec![*唯一の頂点];
        }
        let 戻りの線分 = (self.形 == 等高線の形::閉じた線 && 頂点.len() >= 3).then(|| [頂点[頂点.len() - 1], 頂点[0]]);
        let 各線分 = 頂点.windows(2).map(|対| [対[0], 対[1]]).chain(戻りの線分);
        各線分
            .flat_map(|[始点, 終点]| {
                let 分割の数 = (始点.距離(終点) / 刻み).ceil().max(1.0);
                std::iter::successors(Some(0.0), move |何番目: &f64| (*何番目 + 1.0 <= 分割の数).then_some(*何番目 + 1.0)).map(move |何番目| 始点.終点へ割合だけ進んだ位置(終点, 何番目 / 分割の数))
            })
            .collect()
    }
}

/// 等高線の失敗とは、渡した高さか頂点listが等高線として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 等高線の生成Error {
    /// 高さが有限でない。
    #[error("等高線の高さ{高さ:?}が有限でない")]
    高さが有限でない {
        /// 渡した高さ。
        高さ: メートル,
    },
    /// 頂点が1つも無い。
    #[error("等高線の頂点が1つも無い")]
    頂点が無い,
}

impl M不変Data for 等高線の生成Error {}
impl MValueObject for 等高線の生成Error {}
