//! @explain インスペクターが層6に任せる、参照先の表示と複数の編集の適用。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;
use blitz_prefab_editing_core::プレハブCommand;

#[derive(Debug, Clone, PartialEq)]
pub enum ゲームオブジェクトのインスペクターの層6への求め {
    /// @explain インスペクターで映す参照先を、利用者が開いたプレハブとして扱う。
    参照先のプレハブを映す(開いている編集ファイルの識別子),
    /// @explain 宣言の無い値を外すコマンドの列を、1回の履歴の操作として当てる。
    宣言の無い値を外す {
        ファイル: 開いている編集ファイルの識別子,
        /// @explain 宣言の無い値を外すために、1つの履歴項目として適用するコマンドの列。
        コマンドlist: Vec<プレハブCommand>,
    },
}

impl M不変Data for ゲームオブジェクトのインスペクターの層6への求め {}
impl MValueObject for ゲームオブジェクトのインスペクターの層6への求め {}
