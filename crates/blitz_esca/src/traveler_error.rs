//! 旅行者の現在地と歩行の規則の生成が失敗する理由。破られた不変条件を選択肢で数え上げ、文で言う。
//! 歩行の状態遷移は失敗しない。状態遷移の中で現在地を作れないことはプログラムの誤りであり、状態遷移が停止する(設計オントロジー 3.5.9)。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, メートル毎秒, 大域メートル};

/// 旅行者の現在地の座標が不変条件を満たさなかった理由。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 旅行者の現在地の生成Error {
    #[error("座標(東{東:?}, 北{北:?})が有限な数値でない(NaN または無限大。旅行者の現在地の座標は有限な数値でなければならない)")]
    座標が有限な数値でない { 東: メートル, 北: メートル },
    #[error("座標(東{東:?}, 北{北:?})が単精度で表せない(旅行者の現在地の座標は単精度の表現範囲に収まらなければならない)")]
    座標が単精度で表せない { 東: 大域メートル, 北: 大域メートル },
}

impl M不変Data for 旅行者の現在地の生成Error {}
impl MValueObject for 旅行者の現在地の生成Error {}

/// 歩行の規則の速さが不変条件を満たさなかった理由。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 歩行の規則の生成Error {
    #[error("速さ{速さ:?}が有限な0以上の数値でない(歩行の規則の速さは有限かつ0以上でなければならない)")]
    速さが有限な0以上の数値でない { 速さ: メートル毎秒 },
}

impl M不変Data for 歩行の規則の生成Error {}
impl MValueObject for 歩行の規則の生成Error {}
