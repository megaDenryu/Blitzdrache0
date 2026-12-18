use std::sync::{Mutex, TryLockError};
use std::time::SystemTime;

use blitz_file::ルートの生成Error;

use crate::ログの保存先def::ログの保存先;
use crate::ログの出力状態def::ログの出力状態;
use crate::ログの書き込み結果def::ログの書き込み結果;
use crate::書けなかったログの件数def::書けなかったログの件数;
use crate::通知するログの件数def::通知するログの件数;
use crate::{エディターのログのパス, プロセス番号, ログの1件, ログのwriteError, ログの出力元, ログの起動Kind, ログの重要度};

/// @explain 同期ログの受け手。実行ファイルがArcで共有し、logとpanicフックへ登録する。
pub struct ログの書き手 {
    出力: Mutex<ログの出力状態>,
    保存先: ログの保存先,
    書けなかった件数: 書けなかったログの件数,
    出力元: ログの出力元,
}

impl ログの書き手 {
    /// @explain 起動時刻・プロセス番号・出力元・保存先の問い合わせを受け取る。ファイルにはまだ触らない。
    pub fn new(起動時刻: SystemTime, プロセス番号: プロセス番号, 出力元: ログの出力元, パスを調べる: fn() -> Result<エディターのログのパス, ルートの生成Error>) -> Self {
        Self {
            出力: Mutex::new(ログの出力状態::起動の種類が未決),
            保存先: ログの保存先::new(起動時刻, プロセス番号, パスを調べる),
            書けなかった件数: 書けなかったログの件数::default(),
            出力元,
        }
    }

    /// @explain 起動引数から決めた種類を1度だけ指定して最初の1件を書く。
    pub fn 起動を始める(&self, 種類: ログの起動Kind) {
        let 結果 = self.出力.lock().unwrap_or_else(|理由| 理由.into_inner()).try_set起動の種類(種類);
        if let Err(理由) = 結果 {
            self.writeログの1件(ログの1件::from内容(&self.出力元, ログの重要度::警告, format_args!("ログの起動の種類を指定できなかった: {理由}")));
            return;
        }
        self.writeログの1件(ログの1件::from内容(&self.出力元, ログの重要度::情報, format_args!("起動: {}", 種類.文字列())));
    }

    pub(crate) fn writeログの1件(&self, ログの1件: ログの1件) {
        let mut 出力 = self.出力.lock().unwrap_or_else(|理由| 理由.into_inner());
        let 通知 = self.書けなかった件数.take通知する件数();
        let ログの1件 = ログの1件.with書けなかった件数(通知);
        let 結果 = 出力.try_write通常のログ(&self.保存先, &ログの1件, &self.出力元);
        // @explain 未決の通常出力も整理し、panicで先に確保したパスも次の通常出力で整理する。
        if 出力.take古いログの削除が必要か()
            && let Some(パス) = self.保存先.確保済みのパス()
        {
            パス.保存先().古いログを消す(パス.通常のパス(), &self.出力元);
        }
        self.書き込みの結果を知らせる(結果, &ログの1件, 通知);
    }

    /// @explain ロックを待たずにpanicを保存する。毒されたロックは中身を取り戻し、競合時は別ファイルへ追記する。
    pub fn write_panicの1件(&self, 内容: &std::panic::PanicHookInfo<'_>) {
        let ロック = self.出力.try_lock();
        let 通知 = self.書けなかった件数.take通知する件数();
        let ログの1件 = ログの1件::from_panicの内容(&self.出力元, 内容).with書けなかった件数(通知);
        let 結果 = match ロック {
            Ok(mut 出力) => Some(出力.try_write通常のログ(&self.保存先, &ログの1件, &self.出力元)),
            Err(TryLockError::Poisoned(理由)) => Some(理由.into_inner().try_write通常のログ(&self.保存先, &ログの1件, &self.出力元)),
            Err(TryLockError::WouldBlock) => None,
        };
        if let Some(Ok(ログの書き込み結果::上限に達した(通知))) = &結果 {
            通知.print標準エラーへ写すログの1件();
        }
        let 結果 = match 結果 {
            Some(Ok(ログの書き込み結果::書けた)) => Ok(ログの書き込み結果::書けた),
            Some(Ok(ログの書き込み結果::上限に達した(_) | ログの書き込み結果::上限のため書かなかった) | Err(_)) | None => {
                self.保存先.try_write_panicのファイル(&ログの1件, &self.出力元).map(|()| ログの書き込み結果::書けた)
            }
        };
        self.書き込みの結果を知らせる(結果, &ログの1件, 通知);
    }

    fn 書き込みの結果を知らせる(&self, 結果: Result<ログの書き込み結果, ログのwriteError>, ログの1件: &ログの1件, 通知: 通知するログの件数) {
        match 結果 {
            Ok(ログの書き込み結果::書けた) => (),
            Ok(ログの書き込み結果::上限に達した(上限の通知)) => {
                self.書けなかった件数.通知する件数を戻す(通知);
                上限の通知.print標準エラーへ写すログの1件();
            }
            Ok(ログの書き込み結果::上限のため書かなかった) => self.書けなかった件数.通知する件数を戻す(通知),
            Err(理由) => {
                self.書けなかった件数.失敗を数えて通知する件数を戻す(通知);
                ログの1件::from内容(&self.出力元, ログの重要度::警告, format_args!("ログを書けなかった: {理由}; 未保存={}件", self.書けなかった件数)).print標準エラーへ写すログの1件();
            }
        }
        ログの1件.print標準エラーへ写すログの1件();
    }
}

#[path = "ログの書き手def/ログの受け手の実装.rs"]
mod ログの受け手の実装;
