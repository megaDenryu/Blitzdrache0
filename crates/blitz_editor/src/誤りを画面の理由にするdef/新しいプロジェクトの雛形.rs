//! @explain 新しいプロジェクトを作れなかった理由を、利用者が次に打てる手で分ける。

use blitz_editor_view::{画面に出す理由, 画面の案内};

use crate::プロジェクトの雛形def::{新しいプロジェクトのwriteError, 雛形のwriteError};

impl 画面に出す理由 for 新しいプロジェクトのwriteError {
    fn 画面への案内(&self) -> 画面の案内 {
        match self {
            Self::雛形を書けない(雛形のwriteError::素材フォルダーを作れない(_) | 雛形のwriteError::Gitattributesを書けない(_) | 雛形のwriteError::Gitignoreを書けない(_)) | Self::目印を作れない(_) => {
                画面の案内::from定数("プロジェクトに必要なファイルを書き込めません。", "書き込める場所を選び直してから、もう一度「新しく作る」を押してください。")
            }
        }
    }
}
