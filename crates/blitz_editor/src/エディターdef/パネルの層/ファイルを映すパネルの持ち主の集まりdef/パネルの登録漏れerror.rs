//! @contract パネルの登録漏れError: ファイルを映すよう求められたパネルが、登録の行に無かった誤り。登録は操作の一覧と同じ名乗りから作るので、この誤りはエディターの不変条件の破れであり、画面には想定外の失敗として出す。

use blitz_editor_view::{ファイルを映すパネルの識別子, 画面に出す理由, 画面の案内};

#[derive(Debug, thiserror::Error)]
#[error("ファイルを映すパネル「{0}」を登録していない")]
pub(super) struct パネルの登録漏れError(ファイルを映すパネルの識別子);

impl パネルの登録漏れError {
    pub(super) fn from識別子(識別子: ファイルを映すパネルの識別子) -> Self {
        Self(識別子)
    }
}

impl 画面に出す理由 for パネルの登録漏れError {
    fn 画面への案内(&self) -> 画面の案内 {
        画面の案内::想定外の失敗()
    }
}
