//! 開いているファイルの管理が使うプロジェクトフォルダーと、自動保存を使うときの排他ロックの持ち主。
use crate::プロジェクトフォルダーの実体def::プロジェクトフォルダーの実体;
use crate::{プロジェクトフォルダー, プロジェクトフォルダーの書き換えError, 自動保存の使い方};
use std::fs::{File, OpenOptions, TryLockError};
use std::time::{Duration, Instant};

const ロックを待つ時間: Duration = Duration::from_secs(2);
const ロックを試し直す間隔: Duration = Duration::from_millis(50);

blitz_file::パスの木! {
    /// プロジェクトフォルダーで自動保存が使うファイルの宣言。
    pub(crate) プロジェクトの自動保存のパス {
        /// 自動保存を使う起動だけが排他に開くファイル。
        ロック: ファイル = ".blitz-editor-autosave.lock",
    }
}

pub(crate) struct 使用中のプロジェクトフォルダー {
    プロジェクトフォルダー: プロジェクトフォルダー,
    ロック: Option<(File, プロジェクトフォルダーの実体)>,
}

impl 使用中のプロジェクトフォルダー {
    pub(crate) fn try_new(プロジェクトフォルダー: プロジェクトフォルダー, 使い方: 自動保存の使い方) -> Result<Self, プロジェクトフォルダーの書き換えError> {
        let ロック = match 使い方 {
            自動保存の使い方::使わない => None,
            自動保存の使い方::使う => {
                let パス = プロジェクトの自動保存のパス::ルートから組み立てる(プロジェクトフォルダー.ディレクトリ().clone());
                let 正規化したプロジェクトフォルダー =
                    プロジェクトフォルダーの実体::try_fromプロジェクトフォルダー(パス.このディレクトリ()).map_err(|失敗| プロジェクトフォルダーの書き換えError::ロックの入出力 { 説明: 失敗.to_string() })?;
                let ファイル = OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .read(true)
                    .write(true)
                    .open(パス.ロック().外部の道具へ渡すパス())
                    .map_err(|失敗| プロジェクトフォルダーの書き換えError::ロックの入出力 { 説明: 失敗.to_string() })?;
                try_ロックを取る(&ファイル)?;
                Some((ファイル, 正規化したプロジェクトフォルダー))
            }
        };
        Ok(Self { プロジェクトフォルダー, ロック })
    }
    pub(crate) fn プロジェクトフォルダー(&self) -> &プロジェクトフォルダー {
        &self.プロジェクトフォルダー
    }
    pub(crate) fn 同じ実体か(&self, 新しいプロジェクトフォルダー: &プロジェクトフォルダー) -> std::io::Result<bool> {
        let Some((_, 今)) = &self.ロック else { return Ok(false) };
        let 新しい = プロジェクトフォルダーの実体::try_fromプロジェクトフォルダー(新しいプロジェクトフォルダー.ディレクトリ())?;
        Ok(今.同じ実体か(&新しい))
    }
    pub(crate) fn プロジェクトフォルダーの表記を替える(&mut self, プロジェクトフォルダー: プロジェクトフォルダー) {
        self.プロジェクトフォルダー = プロジェクトフォルダー;
    }
}

// 開いたファイルを受け取り、排他ロックを取得する。競合だけは解放の遅れを待ち、それ以外の入出力の失敗はすぐに返す。
fn try_ロックを取る(ファイル: &File) -> Result<(), プロジェクトフォルダーの書き換えError> {
    let 期限 = Instant::now() + ロックを待つ時間;
    loop {
        match ファイル.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::Error(失敗)) => return Err(プロジェクトフォルダーの書き換えError::ロックの入出力 { 説明: 失敗.to_string() }),
            Err(TryLockError::WouldBlock) => {
                let 残り = 期限.saturating_duration_since(Instant::now());
                if 残り.is_zero() {
                    return Err(プロジェクトフォルダーの書き換えError::別のエディターが開いている);
                }
                std::thread::sleep(ロックを試し直す間隔.min(残り));
            }
        }
    }
}
