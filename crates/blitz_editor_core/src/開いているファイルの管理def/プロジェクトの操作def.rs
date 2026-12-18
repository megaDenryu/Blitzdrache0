//! @explain @contract エクスプローラーで指した項目を、保存と同じ管理の下で作る・動かす・消す。画面から絶対パスを受け取らず、位置の型と置き先の型で受ける。
//! 改名と移動は、元の項目から動いた先の項目を位置の型で求め、同じ動かす計画(`動かす計画def`)で行う。消すは OS のごみ箱へ送る。

use blitz_design::{MValueObject, M不変Data};

use crate::プロジェクトの置き先;

#[path = "プロジェクトの操作def/プロジェクトの操作error.rs"]
mod プロジェクトの操作error;
pub use プロジェクトの操作error::プロジェクトの操作Error;
type 操作Result<値> = Result<値, プロジェクトの操作Error>;

#[path = "プロジェクトの操作def/プロジェクトの項目def.rs"]
mod プロジェクトの項目def;
pub use プロジェクトの項目def::プロジェクトの項目;
#[path = "プロジェクトの操作def/タブの付け替えdef.rs"]
mod タブの付け替えdef;
#[path = "プロジェクトの操作def/動かす計画def.rs"]
mod 動かす計画def;
#[path = "プロジェクトの操作def/項目の場所def.rs"]
mod 項目の場所def;
#[path = "プロジェクトの操作def/項目を作る.rs"]
mod 項目を作る;
#[path = "プロジェクトの操作def/項目を扱う.rs"]
mod 項目を扱う;

/// @explain 利用者が名前の欄に入力した名前。規則に合うかはまだ確かめていない。確かめるのは、元の項目から動いた先の項目を作るとき(`プロジェクトの項目`)の1か所である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 入力した名前(String);

impl M不変Data for 入力した名前 {}
impl MValueObject for 入力した名前 {}

impl 入力した名前 {
    pub fn from入力(入力: String) -> Self {
        Self(入力)
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }
}

/// @explain エクスプローラーからの操作。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum プロジェクトの操作 {
    /// @contract ファイルは最後の拡張子を残す。
    名前を変える(プロジェクトの項目, 入力した名前),
    /// @explain フォルダーの行かプロジェクトの直下へ落とす。
    動かす(プロジェクトの項目, プロジェクトの置き先),
    /// @contract @explain 対象を示して確認した後だけ頼む。横のファイルと一緒に OS のごみ箱へ送る。
    確認して消す(プロジェクトの項目),
    /// @explain 空いた名前のフォルダーを作る。
    フォルダーを作る(プロジェクトの置き先),
}

impl M不変Data for プロジェクトの操作 {}
impl MValueObject for プロジェクトの操作 {}

/// @explain エクスプローラーの操作を行った結果。木のどの行を選び直すかを決める。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum プロジェクトの操作の結果 {
    /// @explain 作った項目。その行で名前を付ける。
    作った(プロジェクトの項目),
    /// @explain 名前を変えたか動かした後の項目。その行を示す。
    動かした(プロジェクトの項目),
    /// @explain OS のごみ箱へ送った。選び直す行は無い。
    消した,
}

impl M不変Data for プロジェクトの操作の結果 {}
impl MValueObject for プロジェクトの操作の結果 {}
