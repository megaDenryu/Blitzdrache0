//! モデルの材質の層Command: 材質の層の割り当てを変える1回の操作。確認は材質の層の編集先が行い、断る理由は `材質の層のコマンドの確認Error` にある。
//! 割り当ては材質の層の中身を変えるので、材質Mapを変える `モデルの材質Command` でなくここに置く。材質の層のコマンドを足すときは、ここへ選択肢と操作の名前を1つずつ足し、材質の層の編集先の振り分けへ確認を1つ足す。`形Command` と `モデル全体の値Command` の選択肢は変えない。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

use crate::{層の識別子, 面の材質};

/// モデルの材質の層Commandとは、材質の層の割り当てを変える1回の操作を、`選んだ面へ材質を割り当てる` で表したもののことである。
#[derive(Debug, Clone, PartialEq)]
pub enum モデルの材質の層Command {
    /// 材質の層の入力で選ばれた面(選択の属性が真の面)へ、材質を割り当てる。
    選んだ面へ材質を割り当てる {
        /// 割り当てる材質の層の識別子。
        層: 層の識別子,
        /// 割り当てる材質。未割り当てを渡すと、選んだ面の割り当てを外す。
        割り当て: 面の材質,
    },
}

impl M不変Data for モデルの材質の層Command {}
impl MStateMachineCommandInput for モデルの材質の層Command {}
impl MCommand for モデルの材質の層Command {}

impl モデルの材質の層Command {
    /// コマンドが書き換える材質の層の識別子。
    pub(crate) fn 名指した層(&self) -> 層の識別子 {
        match self {
            Self::選んだ面へ材質を割り当てる { 層, .. } => *層,
        }
    }

    /// 取り消しとやり直しのメニューに出す操作の名前。
    pub fn 操作の名前(&self) -> &'static str {
        match self {
            Self::選んだ面へ材質を割り当てる { 割り当て, .. } => match 割り当て {
                面の材質::割り当てあり(_) => "材質を割り当てる",
                面の材質::未割り当て => "材質の割り当てを外す",
            },
        }
    }
}
