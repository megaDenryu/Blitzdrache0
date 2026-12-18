//! @explain @contract 経路が時間によって閉じている時間帯。始まりの時刻に経路が閉じ、終わりの時刻に経路が開くという、ステージを作る人が経路へ置く予定の1件を表す。
//! 始まりが終わりより前であることを不変条件に持ち、指定を検査して初めて得られる(`区域Parameter` と同じ様式)。
//! 指定は始まりと終わりを同じ型の2引数で受けるが、取り違えた指定は始まりが終わりより前でないため検査が拒む。

use blitz_design::{MParameter, MValueObject, M不変Data};

use crate::時刻::世界の時刻;

/// @explain @contract 閉じている時間帯を作るための指定。検査を通ると閉じている時間帯になる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 閉じている時間帯Parameter {
    始まり: 世界の時刻,
    終わり: 世界の時刻,
}

impl M不変Data for 閉じている時間帯Parameter {}
impl MParameter for 閉じている時間帯Parameter {}
impl MValueObject for 閉じている時間帯Parameter {}

impl 閉じている時間帯Parameter {
    pub fn new(始まり: 世界の時刻, 終わり: 世界の時刻) -> Self {
        Self { 始まり, 終わり }
    }

    pub fn 始まり(&self) -> 世界の時刻 {
        self.始まり
    }

    pub fn 終わり(&self) -> 世界の時刻 {
        self.終わり
    }

    /// @explain @contract 始まりが終わりより前であることを確認して閉じている時間帯を作る。長さ0の時間帯は、閉じてすぐ開く予定であり何も表さないため拒む。
    pub fn try_into閉じている時間帯(self) -> Result<閉じている時間帯, 閉じている時間帯の生成Error> {
        if self.始まり >= self.終わり {
            return Err(閉じている時間帯の生成Error::始まりが終わりより前でない {
                始まり: self.始まり, 終わり: self.終わり
            });
        }
        Ok(閉じている時間帯 {
            始まり: self.始まり, 終わり: self.終わり
        })
    }
}

/// @explain @contract 経路が閉じている時間帯。始まりの時刻を含み、終わりの時刻を含まない。始まりは終わりより前である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 閉じている時間帯 {
    始まり: 世界の時刻,
    終わり: 世界の時刻,
}

impl M不変Data for 閉じている時間帯 {}
impl MValueObject for 閉じている時間帯 {}

impl 閉じている時間帯 {
    pub fn 始まり(&self) -> 世界の時刻 {
        self.始まり
    }

    pub fn 終わり(&self) -> 世界の時刻 {
        self.終わり
    }
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 閉じている時間帯の生成Error {
    #[error("閉じている時間帯の始まり{始まり:?}が終わり{終わり:?}より前でない(始まりは終わりより前でなければならない)")]
    始まりが終わりより前でない { 始まり: 世界の時刻, 終わり: 世界の時刻 },
}

impl M不変Data for 閉じている時間帯の生成Error {}
impl MValueObject for 閉じている時間帯の生成Error {}
