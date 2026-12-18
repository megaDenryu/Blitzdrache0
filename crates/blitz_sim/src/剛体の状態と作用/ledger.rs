//! @explain @purpose @see 剛体の台帳: 剛体の登録と参照と作用の受け付けを公開する操作サービス(判断23)の最小形。
//! この作業が持つのは登録・参照・作用の6操作・物理の細分からの書き戻しであり、破棄・運動種別の状態遷移・材質・接触の履歴・島・休止・空間索引への登録はIssue #40が足す。
//! 識別子は登録の順に発行する番号であり、破棄が無いこの作業では一覧の添字と一致する。破棄を足す日にこの対応を空きの管理へ置き換える。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断23」。

use super::body::剛体;
use super::placement::配置;
use super::transition_reservation::運動種別の状態遷移の予約;
use super::剛体の操作error::剛体の操作Error;
use super::剛体の識別子def::剛体の識別子;
use super::質量特性def::質量特性;
use super::運動kind::運動Kind;

#[derive(Debug, Clone, PartialEq)]
pub struct 剛体の台帳 {
    剛体list: Vec<剛体>,
    状態遷移の予約: 運動種別の状態遷移の予約,
}

impl 剛体の台帳 {
    pub fn 空() -> Self {
        Self {
            剛体list: Vec::new(),
            状態遷移の予約: 運動種別の状態遷移の予約::空(),
        }
    }

    /// @explain 剛体を登録し、発行した識別子を返す。生成された剛体は起きた状態で始める。
    pub fn try_登録する(&mut self, 配置: 配置, 質量特性: 質量特性, 運動種別: 運動Kind) -> Result<剛体の識別子, 剛体の操作Error> {
        let 番号 = u32::try_from(self.剛体list.len()).map_err(|_| 剛体の操作Error::剛体の数が過大)?;
        let 識別子 = 剛体の識別子::new(番号);
        self.剛体list.push(剛体::new(識別子, 配置, 質量特性, 運動種別));
        Ok(識別子)
    }

    pub fn try_参照する(&self, 識別子: 剛体の識別子) -> Result<&剛体, 剛体の操作Error> {
        self.剛体list.get(識別子.配列添字()).ok_or(剛体の操作Error::剛体が登録されていない { 識別子 })
    }

    // @contract 台帳の内部と物理の細分だけが書き換えのメソッドを持つ。ゲーム側には見せない。
    pub(crate) fn try_書き換える(&mut self, 識別子: 剛体の識別子) -> Result<&mut 剛体, 剛体の操作Error> {
        self.剛体list.get_mut(識別子.配列添字()).ok_or(剛体の操作Error::剛体が登録されていない { 識別子 })
    }

    pub fn 剛体list(&self) -> &[剛体] {
        &self.剛体list
    }

    /// @contract 登録の順に並んだ識別子。物理の細分が剛体を回す順であり、島の順序(判断17)もこの昇順を基準にする。
    pub fn 識別子一覧(&self) -> impl Iterator<Item = 剛体の識別子> + '_ {
        self.剛体list.iter().map(剛体::識別子)
    }

    /// @explain @purpose 構造変更の待ち行列として運動種別の状態遷移の予約を受け付ける(判断7)。
    pub fn 状態遷移の予約(&mut self) -> &mut 運動種別の状態遷移の予約 {
        &mut self.状態遷移の予約
    }

    pub fn 剛体listmut(&mut self) -> &mut [剛体] {
        &mut self.剛体list
    }
}
