//! @explain @contract モデルの材質Command: モデルの材質Mapを変える1回の操作。確認は材質Mapの編集先が行い、断る理由は `モデルの材質のコマンドの確認Error` にある。面への材質の割り当ては材質の層のコマンドであり、ここに含めない。
//! 材質のコマンドを足すときは、ここへ選択肢と操作の名前を1つずつ足し、材質Mapの編集先の振り分けへ確認を1つ足す。`形Command` と `モデル全体の値Command` の選択肢は変えない。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

use crate::{材質, 材質の識別子};

/// @explain @contract モデルの材質Commandとは、モデルの材質Mapを変える1回の操作を、材質を足す・材質を変える・材質を消すのどれかで表したもののことである。どれも各層を再計算しない。
#[derive(Debug, Clone, PartialEq)]
pub enum モデルの材質Command {
    /// @explain @contract 材質を材質Mapへ足す。識別子は、材質Mapが次に発行する材質の識別子と等しくなければならない。
    材質を足す {
        材質: 材質の識別子,
        値: 材質,
    },
    /// @explain 材質の値(名前・基本色・基本色の画像・粗さ・金属度)を置き換える。
    材質を変える {
        材質: 材質の識別子,
        値: 材質,
    },
    /// @explain @contract 材質を材質Mapから消す。消した識別子は使い回さない。
    材質を消す {
        材質: 材質の識別子,
    },
}

impl M不変Data for モデルの材質Command {}
impl MStateMachineCommandInput for モデルの材質Command {}
impl MCommand for モデルの材質Command {}

impl モデルの材質Command {
    /// @purpose 取り消しとやり直しのメニューに出す操作の名前。
    pub fn 操作の名前(&self) -> &'static str {
        match self {
            Self::材質を足す { .. } => "材質を足す",
            Self::材質を変える { .. } => "材質を変える",
            Self::材質を消す { .. } => "材質を消す",
        }
    }
}
