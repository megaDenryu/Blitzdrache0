//! @explain @contract @see 剛体: 識別子と4群の状態(配置・質量特性・運動種別・実行状態)を持つ1つの動的物体(判断2)。フィールドはすべて私有であり、台帳のメソッドだけが書き換える(判断23)。
//! 作用の受け付けと取り出しは`剛体への作用`が、状態の書き換えは子の`状態の変更`が持つ。私有のフィールドへ触れる範囲をこのモジュール階層の中へ閉じるため、剛体は単一のファイルでなくモジュールで持つ。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断2」「判断23」。

#[path = "body/状態の変更.rs"]
mod 状態の変更;

use super::placement::配置;
use super::作用の蓄積器::一刻みの作用の蓄積器;
use super::剛体の操作error::剛体の操作Error;
use super::剛体の識別子def::剛体の識別子;
use super::実行状態def::実行状態;
use super::質量特性def::質量特性;
use super::運動kind::運動Kind;
use super::運動状態def::運動状態;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 剛体 {
    識別子: 剛体の識別子,
    配置: 配置,
    質量特性: 質量特性,
    運動種別: 運動Kind,
    実行状態: 実行状態,
}

impl 剛体 {
    // @explain 生成された剛体は起きた状態で始める(判断7・判断18)。まだ休止したことが無いため起きた理由は持たない。
    pub(in crate::剛体の状態と作用) fn new(識別子: 剛体の識別子, 配置: 配置, 質量特性: 質量特性, 運動種別: 運動Kind) -> Self {
        Self {
            識別子,
            配置,
            質量特性,
            運動種別,
            実行状態: 実行状態::休止したことがなく起きている(),
        }
    }

    pub fn 識別子(&self) -> 剛体の識別子 {
        self.識別子
    }

    pub fn 配置(&self) -> &配置 {
        &self.配置
    }

    pub fn 質量特性(&self) -> &質量特性 {
        &self.質量特性
    }

    pub fn 運動種別(&self) -> &運動Kind {
        &self.運動種別
    }

    pub fn 実行状態(&self) -> 実行状態 {
        self.実行状態
    }

    /// @contract 動的または運動学的の速度。静的な剛体からは型付きエラーで読めない。
    pub fn try_速度(&self) -> Result<運動状態, 剛体の操作Error> {
        self.運動種別.速度().ok_or(剛体の操作Error::静的な剛体は速度を持たない { 識別子: self.識別子 })
    }

    // @explain 作用の受け付けが蓄積器を借りるためのメソッド。触れるのは動的剛体の蓄積器だけである。
    pub(in crate::剛体の状態と作用) fn try_蓄積器を借りる(&mut self) -> Result<&mut 一刻みの作用の蓄積器, 剛体の操作Error> {
        let 識別子 = self.識別子;
        match &mut self.運動種別 {
            運動Kind::動的 { 作用の蓄積器, .. } => Ok(作用の蓄積器),
            運動Kind::運動学的 { .. } => Err(剛体の操作Error::運動学的な剛体へ作用を加えようとした { 識別子 }),
            運動Kind::静的 => Err(剛体の操作Error::静的な剛体へ作用を加えようとした { 識別子 }),
        }
    }
}
