//! @explain @contract 進行のフォルダー: プロジェクトフォルダーの中の、進行の定義のファイルの場所。ファイルシステムに触るのはこのファイルだけである。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトフォルダー;
use blitz_file::絶対ファイルパス;
use blitz_progress::進行の定義;

use crate::{進行のパス, 進行の定義のreadError, 進行の定義のファイル, 進行の定義のファイルの状態};

/// @explain @coupled 進行のフォルダーとは、プロジェクトフォルダーの中の、進行の定義のファイルの場所のことである。パスは `パスの木!` で1か所に宣言する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 進行のフォルダー {
    パス: 進行のパス,
}

impl M不変Data for 進行のフォルダー {}
impl MValueObject for 進行のフォルダー {}

impl 進行のフォルダー {
    /// @explain @contract この関数は、プロジェクトフォルダーの下の進行の定義のファイルの場所を指す値を作る。この時点ではファイルを読まない。
    pub fn fromプロジェクトフォルダー(プロジェクトフォルダー: &プロジェクトフォルダー) -> Self {
        Self {
            パス: 進行のパス::ルートから組み立てる(プロジェクトフォルダー.ディレクトリ().clone()),
        }
    }

    /// @explain @contract 進行の定義のファイルの場所。ファイルが無くても場所は決まっている。
    pub fn ファイル(&self) -> &絶対ファイルパス {
        self.パス.進行のフォルダー().進行の定義のファイル()
    }

    /// @explain 進行の定義のファイルがあるか無いか。ファイルが無いときの読み方は、この状態から決まる。
    pub fn ファイルの状態(&self) -> 進行の定義のファイルの状態 {
        if self.ファイル().在るか() {
            進行の定義のファイルの状態::ある
        } else {
            進行の定義のファイルの状態::無い
        }
    }

    /// @explain @contract このメソッドは、進行の定義のファイルを読んで進行の定義にする。進行の定義のファイルが無いなら、章も時間帯も無い進行の定義を返す。
    pub fn try_read(&self) -> Result<進行の定義, 進行の定義のreadError> {
        match self.ファイルの状態() {
            進行の定義のファイルの状態::無い => Ok(進行の定義::default()),
            進行の定義のファイルの状態::ある => self.try_readファイルの中身(),
        }
    }

    // @explain ファイルがあるときに、中身を読んで進行の定義にする。
    fn try_readファイルの中身(&self) -> Result<進行の定義, 進行の定義のreadError> {
        let ファイル = self.ファイル();
        let バイト列 = ファイル.try_readバイト列().map_err(|理由| 進行の定義のreadError::ファイルを読めない {
            ファイル: ファイル.clone(),
            説明: 理由.to_string(),
        })?;
        進行の定義のファイル::try_parseバイト列(&バイト列)
            .map(進行の定義のファイル::into定義)
            .map_err(|理由| 進行の定義のreadError::中身が正しくない { ファイル: ファイル.clone(), 理由 })
    }
}
