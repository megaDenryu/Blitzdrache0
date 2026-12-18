//! @explain @see 開いているファイルの管理が起動から終了まで使うプロジェクトフォルダーと、自動保存を使うときの排他ロックの持ち主。ロックのファイルのパスはここに1か所だけ宣言し(名前は直下の項目の表が持つ)、ロックを取る操作と、ロックが取られているかを取らずに問う操作が使う。
//! 参照: `_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断2」。
use crate::エディターでの使用状況def::エディターでの使用状況;
use crate::エディターでの使用状況の判定error::エディターでの使用状況の判定Error;
use crate::使用中のプロジェクトフォルダーの生成error::使用中のプロジェクトフォルダーの生成Error;
use crate::{プロジェクトフォルダー, プロジェクトフォルダーの直下の項目, 自動保存の使い方};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::ErrorKind;
use std::time::{Duration, Instant};

const ロックを待つ時間: Duration = Duration::from_secs(2);
const ロックを試し直す間隔: Duration = Duration::from_millis(50);

blitz_file::パスの木! {
    pub(crate) プロジェクトの自動保存のパス {
        /// @purpose 自動保存を使う起動だけが排他に開くファイル。
        ロック: ファイル = (プロジェクトフォルダーの直下の項目::ロック.名前()),
    }
}

/// @proof 使用中のプロジェクトフォルダーとは、開いているファイルの管理が使うプロジェクトフォルダーと、自動保存を使う起動が持つ排他ロックの組のことである。値が消えるとロックが外れる。ロックを持つのは自動保存を使う起動だけである。
pub struct 使用中のプロジェクトフォルダー {
    プロジェクトフォルダー: プロジェクトフォルダー,
    ロック: Option<File>, // 自動保存を使う起動だけが持つ。開いたファイルを閉じると OS がロックを外す
}

impl 使用中のプロジェクトフォルダー {
    /// @explain プロジェクトフォルダーを使い始める。自動保存を使う起動なら、排他ロックを2秒まで 50ミリ秒ごとに試し直して取り、取れなければ別のエディターが開いているとして断る。
    pub fn try_new(プロジェクトフォルダー: プロジェクトフォルダー, 使い方: 自動保存の使い方) -> Result<Self, 使用中のプロジェクトフォルダーの生成Error> {
        let ロック = match 使い方 {
            自動保存の使い方::使わない => None,
            自動保存の使い方::使う => {
                let パス = プロジェクトの自動保存のパス::ルートから組み立てる(プロジェクトフォルダー.ディレクトリ().clone());
                let ファイル = OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .read(true)
                    .write(true)
                    .open(パス.ロック().外部の道具へ渡すパス())
                    .map_err(|失敗| 使用中のプロジェクトフォルダーの生成Error::ロックの入出力 { 説明: 失敗.to_string() })?;
                try_ロックを取る(&ファイル)?;
                Some(ファイル)
            }
        };
        Ok(Self { プロジェクトフォルダー, ロック })
    }

    /// @explain プロジェクトフォルダーのロックが、どこかで取られているかを判定する。ロックのファイルを作らずに開き、無ければ(そのプロジェクトは開かれたことが無いので)「開いていない」を返す。共有のロックを試し、取れなければ「開いている」を返し、取れたらすぐに放して「開いていない」を返す。
    pub fn try_エディターでの使用状況を判定する(プロジェクトフォルダー: &プロジェクトフォルダー) -> Result<エディターでの使用状況, エディターでの使用状況の判定Error> {
        let パス = プロジェクトの自動保存のパス::ルートから組み立てる(プロジェクトフォルダー.ディレクトリ().clone());
        let ファイル = match OpenOptions::new().read(true).open(パス.ロック().外部の道具へ渡すパス()) {
            Ok(ファイル) => ファイル,
            Err(失敗) if 失敗.kind() == ErrorKind::NotFound => return Ok(エディターでの使用状況::開いていない),
            Err(失敗) => return Err(エディターでの使用状況の判定Error::ロックの入出力 { 説明: 失敗.to_string() }),
        };
        match ファイル.try_lock_shared() {
            Ok(()) => {
                // @external 注意: ファイルを閉じるだけでは Windows のロックの解放が遅れうるため、明示して放してから閉じる。
                ファイル.unlock().map_err(|失敗| エディターでの使用状況の判定Error::ロックの入出力 { 説明: 失敗.to_string() })?;
                Ok(エディターでの使用状況::開いていない)
            }
            Err(TryLockError::WouldBlock) => Ok(エディターでの使用状況::開いている),
            Err(TryLockError::Error(失敗)) => Err(エディターでの使用状況の判定Error::ロックの入出力 { 説明: 失敗.to_string() }),
        }
    }

    pub fn プロジェクトフォルダー(&self) -> &プロジェクトフォルダー {
        &self.プロジェクトフォルダー
    }

    /// @explain この起動が自動保存を使うか。作るときに自動保存を使うと決めた値だけがロックを持つため、ロックの有無から答える。
    pub fn 自動保存の使い方(&self) -> 自動保存の使い方 {
        match self.ロック {
            Some(_) => 自動保存の使い方::使う,
            None => 自動保存の使い方::使わない,
        }
    }
}

// @explain 開いたファイルを受け取り、排他ロックを取得する。競合だけは解放の遅れを待ち、それ以外の入出力の失敗はすぐに返す。
fn try_ロックを取る(ファイル: &File) -> Result<(), 使用中のプロジェクトフォルダーの生成Error> {
    let 期限 = Instant::now() + ロックを待つ時間;
    loop {
        match ファイル.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::Error(失敗)) => return Err(使用中のプロジェクトフォルダーの生成Error::ロックの入出力 { 説明: 失敗.to_string() }),
            Err(TryLockError::WouldBlock) => {
                let 残り = 期限.saturating_duration_since(Instant::now());
                if 残り.is_zero() {
                    return Err(使用中のプロジェクトフォルダーの生成Error::別のエディターが開いている);
                }
                std::thread::sleep(ロックを試し直す間隔.min(残り));
            }
        }
    }
}
