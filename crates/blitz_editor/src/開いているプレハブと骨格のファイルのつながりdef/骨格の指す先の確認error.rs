//! @explain 骨格を新しく作る前に、プレハブがそれを指せるか確かめたときの誤り。

use blitz_editor_view::{画面に出す理由, 画面の案内};
use blitz_prefab_editing_core::プレハブのコマンドの確認Error;

/// @explain 骨格の指す先の確認Errorとは、指す側のプレハブが無いか、その操作を断った理由のことである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 骨格の指す先の確認Error {
    #[error("骨格のファイルを指させるプレハブが開いていない")]
    プレハブが開いていない,
    #[error(transparent)]
    指す先を替えられない(プレハブのコマンドの確認Error),
}

impl 画面に出す理由 for 骨格の指す先の確認Error {
    fn 画面への案内(&self) -> 画面の案内 {
        match self {
            Self::プレハブが開いていない => 画面の案内::from定数("骨格を使うプレハブが開いていません。", "プレハブを開いてから、もう一度操作してください。"),
            Self::指す先を替えられない(理由) => 理由.画面への案内(),
        }
    }
}
