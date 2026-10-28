//! 要求の受け手が使う置き場と、自動保存を使うときの排他ロックの持ち主。
use crate::{プロジェクト置き場, プロジェクト置き場の書き換えError, 自動保存の使い方};
use std::fs::{File, OpenOptions, TryLockError};

blitz_file::パスの木! {
    /// プロジェクト置き場で自動保存が使うファイルの宣言。
    pub(crate) プロジェクトの自動保存のパス {
        /// 自動保存を使う起動だけが排他に開くファイル。
        ロック: ファイル = ".blitz-editor-autosave.lock",
    }
}

pub(crate) struct 使用中のプロジェクト置き場 {
    置き場: プロジェクト置き場,
    ロック: Option<(File, std::path::PathBuf)>,
}

impl 使用中のプロジェクト置き場 {
    pub(crate) fn try_new(置き場: プロジェクト置き場, 使い方: 自動保存の使い方) -> Result<Self, プロジェクト置き場の書き換えError> {
        let ロック = match 使い方 {
            自動保存の使い方::使わない => None,
            自動保存の使い方::使う => {
                let パス = プロジェクトの自動保存のパス::ルートから組み立てる(置き場.ディレクトリ().clone());
                let 正規化した置き場 = std::fs::canonicalize(パス.このディレクトリ().外部の道具へ渡すパス()).map_err(|失敗| プロジェクト置き場の書き換えError::ロックの入出力 { 説明: 失敗.to_string() })?;
                let ファイル = OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .read(true)
                    .write(true)
                    .open(パス.ロック().外部の道具へ渡すパス())
                    .map_err(|失敗| プロジェクト置き場の書き換えError::ロックの入出力 { 説明: 失敗.to_string() })?;
                ファイル.try_lock().map_err(|失敗| match 失敗 {
                    TryLockError::WouldBlock => プロジェクト置き場の書き換えError::別のエディターが開いている,
                    TryLockError::Error(失敗) => プロジェクト置き場の書き換えError::ロックの入出力 { 説明: 失敗.to_string() },
                })?;
                Some((ファイル, 正規化した置き場))
            }
        };
        Ok(Self { 置き場, ロック })
    }
    pub(crate) fn 置き場(&self) -> &プロジェクト置き場 {
        &self.置き場
    }
    pub(crate) fn 同じ実体か(&self, 新しい置き場: &プロジェクト置き場) -> std::io::Result<bool> {
        let Some((_, 今)) = &self.ロック else { return Ok(false) };
        let 新しい = std::fs::canonicalize(新しい置き場.ディレクトリ().外部の道具へ渡すパス())?;
        Ok(*今 == 新しい)
    }
    pub(crate) fn 置き場の表記を替える(&mut self, 置き場: プロジェクト置き場) {
        self.置き場 = 置き場;
    }
}
