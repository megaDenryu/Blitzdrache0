//! @explain @contract クリップが占める半開きの区間。始まりを含み終わりを含まない。同じトラックのクリップどうしが重ならないことの確認は、トラックが持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::{タイムラインの時刻, タイムラインの時間差};

/// @explain @contract クリップの区間とは、クリップが占める半開きの区間 [始まり, 終わり) のことである。始まりは終わりより前にあり、終わりと始まりの差は時刻の整数に収まる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct クリップの区間 {
    始まり: タイムラインの時刻,
    終わり: タイムラインの時刻,
}

impl M不変Data for クリップの区間 {}
impl MValueObject for クリップの区間 {}

impl クリップの区間 {
    /// @contract 始まりが終わりより前であることと、長さが時刻の整数に収まることを確認して、クリップの区間を作る。
    pub fn try_from始まりと終わり(始まり: タイムラインの時刻, 終わり: タイムラインの時刻) -> Result<Self, クリップの区間の生成Error> {
        if 始まり >= 終わり {
            return Err(クリップの区間の生成Error::始まりが終わりより前でない { 始まり, 終わり });
        }
        if 終わり.フリック数().checked_sub(始まり.フリック数()).is_none() {
            return Err(クリップの区間の生成Error::長さが時刻の整数に収まらない { 始まり, 終わり });
        }
        Ok(Self { 始まり, 終わり })
    }

    /// @explain 区間の始まり。この時刻を含む。
    pub fn 始まり(&self) -> タイムラインの時刻 {
        self.始まり
    }

    /// @explain 区間の終わり。この時刻を含まない。
    pub fn 終わり(&self) -> タイムラインの時刻 {
        self.終わり
    }

    pub fn 長さ(&self) -> タイムラインの時間差 {
        self.終わり.calc始点からの時間差(self.始まり)
    }

    /// @explain 時刻が区間の中にあるか。始まりは含み、終わりは含まない。
    pub fn 含むか(&self, 時刻: タイムラインの時刻) -> bool {
        self.始まり <= 時刻 && 時刻 < self.終わり
    }

    /// @explain @contract 区間の始まりから時刻までの時間を計算する。前提: 時刻が区間の中にある。
    pub(crate) fn calc経過(&self, 時刻: タイムラインの時刻) -> タイムラインの時間差 {
        時刻.calc始点からの時間差(self.始まり)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum クリップの区間の生成Error {
    /// @contract 始まりが終わり以後である。長さ0のクリップは作れず、1つの時刻だけで起きる出来事はシグナルで表す。
    #[error("クリップの始まり({始まり:?})が終わり({終わり:?})より前でない")]
    始まりが終わりより前でない {
        始まり: タイムラインの時刻,
        終わり: タイムラインの時刻,
    },
    #[error("クリップの始まり({始まり:?})から終わり({終わり:?})までの長さが時刻の整数に収まらない")]
    長さが時刻の整数に収まらない {
        始まり: タイムラインの時刻,
        終わり: タイムラインの時刻,
    },
}

impl M不変Data for クリップの区間の生成Error {}
impl MValueObject for クリップの区間の生成Error {}
