//! @explain @purpose 台帳が公開する作用の6操作(判断6・判断23)。識別子で剛体を検索して剛体の受け付けへ委ねる。触れるのはその剛体の蓄積器だけである。
//! 休止中の剛体へ作用を投入すると島が再開する規則(判断18)はIssue #40が足す。

use blitz_math::{ワールド, 力, 回転力, 回転衝撃, 衝撃};

use super::ledger::剛体の台帳;
use super::作用点def::作用点;
use super::刻みの入力::{一刻みの入力, 一度だけ適用する衝撃};
use super::剛体の操作error::剛体の操作Error;
use super::剛体の識別子def::剛体の識別子;

impl 剛体の台帳 {
    pub fn try_重心へ力を加える(&mut self, 識別子: 剛体の識別子, 力: 力<ワールド>) -> Result<(), 剛体の操作Error> {
        self.try_書き換える(識別子)?.try_重心へ力を加える(力)
    }

    pub fn try_重心へ衝撃を加える(&mut self, 識別子: 剛体の識別子, 衝撃: 衝撃<ワールド>) -> Result<(), 剛体の操作Error> {
        self.try_書き換える(識別子)?.try_重心へ衝撃を加える(衝撃)
    }

    pub fn try_回転力を加える(&mut self, 識別子: 剛体の識別子, 回転力: 回転力<ワールド>) -> Result<(), 剛体の操作Error> {
        self.try_書き換える(識別子)?.try_回転力を加える(回転力)
    }

    pub fn try_回転衝撃を加える(&mut self, 識別子: 剛体の識別子, 回転衝撃: 回転衝撃<ワールド>) -> Result<(), 剛体の操作Error> {
        self.try_書き換える(識別子)?.try_回転衝撃を加える(回転衝撃)
    }

    pub fn try_点へ力を加える(&mut self, 識別子: 剛体の識別子, 作用点: 作用点, 力: 力<ワールド>) -> Result<(), 剛体の操作Error> {
        self.try_書き換える(識別子)?.try_点へ力を加える(作用点, 力)
    }

    pub fn try_点へ衝撃を加える(&mut self, 識別子: 剛体の識別子, 作用点: 作用点, 衝撃: 衝撃<ワールド>) -> Result<(), 剛体の操作Error> {
        self.try_書き換える(識別子)?.try_点へ衝撃を加える(作用点, 衝撃)
    }

    // @explain 工程2の取り出し。物理刻みの開始で動的な剛体ごとに1回呼び、蓄積器を空へ戻す。
    pub(crate) fn try_take作用(&mut self, 識別子: 剛体の識別子) -> Result<(一刻みの入力, 一度だけ適用する衝撃), 剛体の操作Error> {
        self.try_書き換える(識別子)?.try_take作用()
    }
}
