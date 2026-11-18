//! 一覧のファイルを読む関数と書く関数。書き戻しの可否は、層3の `自動で書き戻すファイル` が読んだ結果から決めて持つ。

use super::一覧の保存の形def::一覧の保存の形;
use super::登録したプロジェクトlistdef::登録したプロジェクトList;
use super::{一覧のreadError, 一覧のwriteError};
use blitz_editor_core::{エディターの利用者ごとの設定のパス, 書き戻した結果, 絶対ファイルパス, 自動で書き戻すファイル, 読めなかった理由の判定};

/// 一覧のファイルとは、一覧を保存するファイルのことである。読んだ結果で書き戻しの可否が決まる。
pub(super) struct 一覧のファイル {
    ファイル: 自動で書き戻すファイル,
}

impl 一覧のファイル {
    /// 保存先から読み、読めなければ空の一覧と理由を返す。書き戻しの可否は、読んだ結果で決める。内容が壊れていたファイルは、退避先へ写し、写せなかったことをログへ書く。
    pub(super) fn read(保存先: エディターの利用者ごとの設定のパス) -> (Self, 登録したプロジェクトList, Option<一覧のreadError>) {
        let パス = 保存先.エディターの設定().ブリッツランチャーのプロジェクトの一覧().clone();
        let (行, 失敗) = match Self::try_read行(&パス) {
            Ok(行) => (行, None),
            Err(理由) => (登録したプロジェクトList::default(), Some(理由)),
        };
        let ファイル = 自動で書き戻すファイル::fromパスと読めなかった理由(パス, 失敗.as_ref().map(一覧のreadError::to読めなかった理由kind));
        if let Some(理由) = ファイル.退避できなかった理由() {
            log::warn!("[blitz_editor] {理由}。この起動のあいだは書き戻さない");
        }
        (Self { ファイル }, 行, 失敗)
    }

    /// 保存先を読み直し、読めたときだけ、読んだ結果で書き戻しの可否を決め直す。読めたときの理由は無いので、退避は起きない。ファイルが無いときは空の一覧を返す。読めなかったときは、可否を替えずに理由を返す。
    pub(super) fn try_readし直す(&mut self) -> Result<登録したプロジェクトList, 一覧のreadError> {
        let 行 = Self::try_read行(self.ファイル.パス())?;
        self.ファイル = 自動で書き戻すファイル::fromパスと読めなかった理由(self.ファイル.パス().clone(), None);
        Ok(行)
    }

    fn try_read行(パス: &絶対ファイルパス) -> Result<登録したプロジェクトList, 一覧のreadError> {
        match パス.try_読む() {
            Ok(内容) => 一覧の保存の形::try_from内容(&内容)?.try_into行(),
            Err(理由) if 理由.kind() == std::io::ErrorKind::NotFound => Ok(登録したプロジェクトList::default()),
            Err(理由) => Err(理由.into()),
        }
    }

    pub(super) fn try_write(&self, 行: &登録したプロジェクトList) -> Result<書き戻した結果, 一覧のwriteError> {
        let 内容 = 一覧の保存の形::try_from行(行)?.try_to内容()?;
        Ok(self.ファイル.try_write(&内容)?)
    }
}
