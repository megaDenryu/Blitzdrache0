//! 一覧の保存先と、最後に読んだ結果で決める書き戻しの可否。

use super::一覧の保存の形def::一覧の保存の形;
use super::登録したプロジェクトlistdef::登録したプロジェクトList;
use super::{一覧のreadError, 一覧のwriteError, 一覧を書いた結果};
use blitz_editor_core::{エディターの利用者ごとの設定のパス, 書き戻しの可否};

/// 一覧のファイルとは、保存先と、最後に読んだときに決めた書き戻しの可否の組のことである。
pub(super) struct 一覧のファイル {
    保存先: エディターの利用者ごとの設定のパス,
    書き戻しの可否: 書き戻しの可否,
}

impl 一覧のファイル {
    pub(super) fn read(保存先: エディターの利用者ごとの設定のパス) -> (Self, 登録したプロジェクトList, Option<一覧のreadError>) {
        let (行, 失敗, 可否) = Self::read保存先(&保存先);
        (Self { 保存先, 書き戻しの可否: 可否 }, 行, 失敗)
    }

    /// 保存先を読み直し、読めたときだけ書き戻しの可否も今読んだときのものに替える。ファイルが無いときは空の一覧を返す。読めなかったときは、可否を替えずに理由を返す。
    pub(super) fn try_readし直す(&mut self) -> Result<登録したプロジェクトList, 一覧のreadError> {
        let 行 = Self::try_read行(&self.保存先)?;
        self.書き戻しの可否 = 書き戻しの可否::書き戻してよい;
        Ok(行)
    }

    fn read保存先(保存先: &エディターの利用者ごとの設定のパス) -> (登録したプロジェクトList, Option<一覧のreadError>, 書き戻しの可否) {
        match Self::try_read行(保存先) {
            Ok(行) => (行, None, 書き戻しの可否::書き戻してよい),
            Err(理由) => {
                let 可否 = 理由.書き戻しの可否();
                (登録したプロジェクトList::default(), Some(理由), 可否)
            }
        }
    }

    fn try_read行(保存先: &エディターの利用者ごとの設定のパス) -> Result<登録したプロジェクトList, 一覧のreadError> {
        match 保存先.エディターの設定().ブリッツランチャーのプロジェクトの一覧().try_読む() {
            Ok(内容) => 一覧の保存の形::try_from内容(&内容)?.try_into行(),
            Err(理由) if 理由.kind() == std::io::ErrorKind::NotFound => Ok(登録したプロジェクトList::default()),
            Err(理由) => Err(理由.into()),
        }
    }

    pub(super) fn try_write(&self, 行: &登録したプロジェクトList) -> Result<一覧を書いた結果, 一覧のwriteError> {
        if !self.書き戻しの可否.書いてよいか() {
            return Ok(一覧を書いた結果::書き戻さなかった);
        }
        let 内容 = 一覧の保存の形::try_from行(行)?.try_to内容()?;
        self.保存先.エディターの設定().ブリッツランチャーのプロジェクトの一覧().try_親のディレクトリを作って一時ファイル経由で書き込む(&内容)?;
        Ok(一覧を書いた結果::書いた)
    }
}
