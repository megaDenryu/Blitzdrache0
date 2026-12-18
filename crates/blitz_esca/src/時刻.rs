//! @explain @contract @purpose @external 世界の時刻。世界が始まってから経った時間であり、有限かつ0以上を不変条件に持つ値オブジェクトである。
//! 経過時間(1回の状態遷移が進める時間の長さ)と別の型にするのは、時刻どうしの前後の比較と、時刻に長さを足して次の時刻を得る演算は意味を持つが、
//! 時刻どうしを足す演算は意味を持たないためである。経路の閉じている時間帯の端と、状態遷移パラメータが持つ刻みの始まりの時刻がこの型で表される。
//!
//! 中身を倍精度の `大域秒`(永続世界の絶対時刻の単位型)で持つ。単精度の秒では、約2^19秒(約6日)から先で表現の刻みが1/32秒を超え、
//! 始まりの時刻に1/60秒を足しても始まりの時刻のままになる。すると刻みの区間が空になり、その刻みに来るはずの時刻の予定が来なくなるためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域秒;

use crate::経過時間def::経過時間;

/// @explain @contract 世界が始まってから経った、有限かつ0以上の時間。`try_new` を通らずには作れない。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 世界の時刻(大域秒);

impl M不変Data for 世界の時刻 {}
impl MValueObject for 世界の時刻 {}

impl 世界の時刻 {
    /// @explain @contract 値が有限かつ0以上であることを確認して時刻を作る。
    pub fn try_new(値: 大域秒) -> Result<Self, 世界の時刻の生成Error> {
        let 生値 = 値.値();
        if !生値.is_finite() || 生値 < 0.0 {
            return Err(世界の時刻の生成Error::有限な0以上の数値でない { 値 });
        }
        Ok(Self(値))
    }

    /// @explain 世界が始まった時刻(0秒)。
    pub fn 世界の始まり() -> Self {
        Self(大域秒::new(0.0))
    }

    /// @explain @contract @purpose @external この時刻から経過時間だけ進んだ時点の大域秒。呼ぶのは状態遷移パラメータの刻みの終わりを求めるメソッドだけであり、
    /// 刻みの終わりと次の刻みの始まりを同じ1つの足し算から作る(別の数え方で次の始まりを作ると、隣り合う刻みの区間に隙間か重なりができる)。
    /// 和は倍精度の表現範囲を超えて無限大になりうるため、時刻の型でなく大域秒で返す。
    pub(crate) fn 経過時間だけ進んだ大域秒(&self, 経過: 経過時間) -> 大域秒 {
        self.0 + 大域秒::new(f64::from(経過.秒().値()))
    }

    pub fn 大域秒(&self) -> 大域秒 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 世界の時刻の生成Error {
    #[error("世界の時刻{値:?}が有限な0以上の数値でない(世界の時刻は有限かつ0以上でなければならない)")]
    有限な0以上の数値でない { 値: 大域秒 },
}

impl M不変Data for 世界の時刻の生成Error {}
impl MValueObject for 世界の時刻の生成Error {}
