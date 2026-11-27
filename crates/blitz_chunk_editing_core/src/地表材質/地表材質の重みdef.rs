//! チャンク1つの格子点ごとの層の重みlist。格子は高さ場と同じ格子点であり、並べる順は南の行が外側、東の列が内側である。
//! 材質の押し当ては新しい重みlistを返し、元の値を書き換えない。

use blitz_design::{MValueObject, M不変Data};

use super::層の重みdef::層の重み;
use super::材質の押し当てdef::材質の押し当て;
use crate::高さ場の格子の寸法;

/// 地表材質の重みとは、チャンク1つの格子点ごとの層の重みlistと、その格子の寸法の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 地表材質の重み {
    寸法: 高さ場の格子の寸法,
    重みlist: Vec<層の重み>,
}

impl M不変Data for 地表材質の重み {}
impl MValueObject for 地表材質の重み {}

impl 地表材質の重み {
    /// どの格子点も草だけの重みにする。新しいファイルの地表である。
    pub fn 草だけで作る(寸法: 高さ場の格子の寸法) -> Self {
        Self {
            寸法,
            重みlist: vec![層の重み::草だけの重み(); 寸法.格子点の総数()],
        }
    }

    /// 重みlistが格子点の総数と同じ長さであることを確かめて作る。
    pub fn try_from重みlist(寸法: 高さ場の格子の寸法, 重みlist: Vec<層の重み>) -> Result<Self, 地表材質の重みの生成Error> {
        if 重みlist.len() != 寸法.格子点の総数() {
            return Err(地表材質の重みの生成Error::重みの数が格子点の総数と合わない {
                重みの数: 重みlist.len(),
                格子点の総数: 寸法.格子点の総数(),
            });
        }
        Ok(Self { 寸法, 重みlist })
    }

    /// 格子の寸法。
    pub fn 寸法(&self) -> 高さ場の格子の寸法 {
        self.寸法
    }

    /// 格子点ごとの層の重みlist。
    pub fn 重みlist(&self) -> &[層の重み] {
        &self.重みlist
    }

    /// into重みlist。重みlistの確保を次の切り出しで使い回すために使う。
    pub fn into重みlist(self) -> Vec<層の重み> {
        self.重みlist
    }

    /// 材質の押し当てを1回塗った重みを返す。半径が覆う格子の範囲だけを走査する。
    #[must_use]
    pub fn apply材質の押し当て(self, 押し当て: &材質の押し当て) -> Self {
        let 一辺 = usize::from(self.寸法.一辺の格子点の数());
        let (間隔, 半分) = (self.寸法.倍精度の格子間隔(), self.寸法.倍精度の一辺の半分の長さ());
        let mut 重みlist = self.重みlist;
        for 南の添字 in 押し当て.走査する南の添字の範囲(self.寸法) {
            for 東の添字 in 押し当て.走査する東の添字の範囲(self.寸法) {
                let 番号 = usize::from(南の添字) * 一辺 + usize::from(東の添字);
                let 東 = f64::from(東の添字) * 間隔 - 半分;
                let 南 = f64::from(南の添字) * 間隔 - 半分;
                重みlist[番号] = 押し当て.格子点の重みへ塗る(重みlist[番号], 東, 南);
            }
        }
        Self { 重みlist, ..self }
    }
}

/// 地表材質の重みの失敗とは、重みlistが地表材質の重みとして使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 地表材質の重みの生成Error {
    /// 重みの数が格子点の総数と合わない。
    #[error("層の重みの数{重みの数}が格子点の総数{格子点の総数}と合わない")]
    重みの数が格子点の総数と合わない {
        /// 渡した重みの数。
        重みの数: usize,
        /// 寸法が求める格子点の総数。
        格子点の総数: usize,
    },
}

impl M不変Data for 地表材質の重みの生成Error {}
impl MValueObject for 地表材質の重みの生成Error {}
