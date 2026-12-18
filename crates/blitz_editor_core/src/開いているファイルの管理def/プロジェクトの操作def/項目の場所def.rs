//! @explain @contract 項目の場所: エクスプローラーで動かす・消す項目1つの、ディスクの上の絶対の場所。標準ライブラリのファイルシステムの関数と OS のごみ箱へ生の `Path` を渡すのは、この型のメソッドの中だけである(`外部の道具へ渡すパス`)。

use std::fs;
use std::io;
use std::path::Path;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::{プロジェクトの操作Error, 操作Result};
use crate::プロジェクトフォルダーの実体def::try_在る部分を正規化する;
use crate::実体の表記def::実体の表記;

/// @proof 項目の場所とは、エクスプローラーで動かすか消す項目1つの、ファイルかフォルダーの絶対の場所のことである。
#[derive(Debug, Clone)]
pub(super) enum 項目の場所 {
    ファイル(絶対ファイルパス),
    フォルダー(絶対ディレクトリパス),
}

impl 項目の場所 {
    fn パス(&self) -> &Path {
        match self {
            Self::ファイル(ファイル) => ファイル.外部の道具へ渡すパス(),
            Self::フォルダー(フォルダー) => フォルダー.外部の道具へ渡すパス(),
        }
    }

    // @explain @contract 何も無い場所か。壊れたリンクを空きとみなさず、読み取りの失敗も握り潰さない。
    pub(super) fn try_空いているか(&self) -> io::Result<bool> {
        match fs::symlink_metadata(self.パス()) {
            Ok(_) => Ok(false),
            Err(理由) if 理由.kind() == io::ErrorKind::NotFound => Ok(true),
            Err(理由) => Err(理由),
        }
    }

    // @explain @external リンク(Windows の再解析ポイントを含む)でなく、ファイルかフォルダーの種類が合うかを確かめる。
    pub(super) fn check種類が合うか(&self) -> 操作Result<()> {
        let 属性 = fs::symlink_metadata(self.パス())?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            const 再解析ポイント: u32 = 0x400;
            if 属性.file_attributes() & 再解析ポイント != 0 {
                return Err(プロジェクトの操作Error::対象が違う);
            }
        }
        let 合うか = match self {
            Self::ファイル(_) => 属性.is_file(),
            Self::フォルダー(_) => 属性.is_dir(),
        };
        if !合うか {
            return Err(プロジェクトの操作Error::対象が違う);
        }
        Ok(())
    }

    // @explain 在る部分を正規化した実体。開いているタブの保存先の実体と比べる。
    pub(super) fn try_実体(&self) -> io::Result<実体の表記> {
        Ok(実体の表記::from正規化したパス(&try_在る部分を正規化する(self.パス())?))
    }

    // @explain @contract 先が空いているか、大文字と小文字だけが違う同じ実体であれば、動かせる先である。
    pub(super) fn try_動かせる先か(&self, 先: &Self) -> io::Result<bool> {
        Ok(先.try_空いているか()? || (!self.try_空いているか()? && self.try_実体()? == 先.try_実体()?))
    }

    // @explain @contract 先へ動かす。既にある名前を上書きしない。大文字と小文字だけを変えるときは同じ実体の名前を付け替える。
    pub(super) fn try_動かす(&self, 先: &Self) -> io::Result<()> {
        if !先.try_空いているか()? {
            if self.try_実体()? != 先.try_実体()? {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "移動先が既にあります。"));
            }
            return fs::rename(self.パス(), 先.パス());
        }
        match self {
            Self::フォルダー(_) => fs::rename(self.パス(), 先.パス()),
            Self::ファイル(_) => {
                // @external @explain 注意: rename は同名のファイルを上書きしうる。先に同じファイルに新しい名前を付けてから元の名前を外す。
                fs::hard_link(self.パス(), 先.パス())?;
                if let Err(失敗) = fs::remove_file(self.パス()) {
                    fs::remove_file(先.パス()).map_err(|理由| io::Error::other(format!("{失敗}。追加した名前も外せません: {理由}")))?;
                    return Err(失敗);
                }
                Ok(())
            }
        }
    }

    // @explain @contract 場所の列を、1回の頼みで OS のごみ箱へ送る。送れなければ何も消さない。
    pub(super) fn try_ごみ箱へ送る(場所list: &[Self]) -> 操作Result<()> {
        trash::delete_all(場所list.iter().map(Self::パス)).map_err(プロジェクトの操作Error::ごみ箱へ送れない)
    }

    // @explain 詳しい内容(ログ)に書く絶対の表記。
    pub(super) fn 詳しい表記(&self) -> String {
        self.パス().display().to_string()
    }
}

// @explain @purpose 置き先から直下までのフォルダーが、どれもリンクでない本物のフォルダーかを確かめる。リンクをたどった先に作ったり動かしたりしないためである。
pub(super) fn check置き先までがフォルダーか(置き先: &crate::プロジェクトの置き先, 根: &絶対ディレクトリパス) -> 操作Result<()> {
    let mut 今 = 置き先.clone();
    while let crate::プロジェクトの置き先::フォルダー(位置) = 今 {
        項目の場所::フォルダー(位置.to絶対ディレクトリパス(根)).check種類が合うか()?;
        今 = 位置.置き先();
    }
    Ok(())
}
