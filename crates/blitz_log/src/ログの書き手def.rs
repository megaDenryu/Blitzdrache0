use std::sync::{Mutex, TryLockError};
use std::time::SystemTime;

use blitz_file::ルートの生成Error;

use crate::ログの保存先def::ログの保存先;
use crate::ログの出力def::ログの出力;
use crate::書けなかったログの件数def::書けなかったログの件数;
use crate::{エディターのログのパス, ログの1件, ログのwriteError, ログの起動Kind, ログの重さ};

/// 同期ログの受け手。実行ファイルがArcで共有し、logとpanicフックへ登録する。
pub struct ログの書き手 {
    出力: Mutex<ログの出力>,
    保存先: ログの保存先,
    書けなかった件数: 書けなかったログの件数,
    時計を読む: fn() -> SystemTime,
    出した場所: &'static str,
}

impl ログの書き手 {
    /// 起動時刻・プロセス番号・出した場所・時計・保存先の問い合わせを受け取る。ファイルにはまだ触らない。
    pub fn new(起動時刻: SystemTime, プロセス番号: u32, 出した場所: &'static str, 時計を読む: fn() -> SystemTime, パスを調べる: fn() -> Result<エディターのログのパス, ルートの生成Error>) -> Self {
        Self {
            出力: Mutex::new(ログの出力::起動の種類が未決),
            保存先: ログの保存先::new(起動時刻, プロセス番号, パスを調べる),
            書けなかった件数: 書けなかったログの件数::default(),
            時計を読む,
            出した場所,
        }
    }

    /// 起動引数から決めた種類を1度だけ指定して最初の1件を書く。通常の起動経路でだけ古いログを消す。
    pub fn 起動を始める(&self, 種類: ログの起動Kind) {
        let 結果 = self.出力.lock().unwrap_or_else(|理由| 理由.into_inner()).try_set起動の種類(種類);
        if let Err(理由) = 結果 {
            self.writeログの1件(ログの1件::from内容((self.時計を読む)(), ログの重さ::警告, self.出した場所, format_args!("ログの起動の種類を指定できなかった: {理由}")));
            return;
        }
        self.writeログの1件(ログの1件::from内容((self.時計を読む)(), ログの重さ::情報, self.出した場所, format_args!("起動: {}", 種類.文字列())));
        self.保存先.古いログを消す((self.時計を読む)(), self.出した場所);
    }

    pub(crate) fn writeログの1件(&self, 行: ログの1件) {
        let mut 出力 = self.出力.lock().unwrap_or_else(|理由| 理由.into_inner());
        let 通知 = self.書けなかった件数.take通知する件数();
        let 行 = 行.with書けなかった件数(&通知);
        let 結果 = 出力.try_write通常のファイル(&self.保存先, &行, &self.上限の行());
        self.write結果を知らせる(結果, &行, 通知);
    }

    /// ロックを待たずにpanicを保存する。毒されたロックは中身を取り戻し、競合時は別ファイルへ追記する。
    pub fn write_panicの1件(&self, 内容: &std::panic::PanicHookInfo<'_>) {
        let ロック = self.出力.try_lock();
        let 通知 = self.書けなかった件数.take通知する件数();
        let 行 = ログの1件::panicの1件を組み立てる((self.時計を読む)(), self.出した場所, 内容).with書けなかった件数(&通知);
        let 結果 = match ロック {
            Ok(mut 出力) => 出力.try_write通常のファイル(&self.保存先, &行, &self.上限の行()),
            Err(TryLockError::Poisoned(理由)) => 理由.into_inner().try_write通常のファイル(&self.保存先, &行, &self.上限の行()),
            Err(TryLockError::WouldBlock) => Ok(false),
        };
        let 結果 = match 結果 {
            Ok(true) => Ok(true),
            Ok(false) | Err(_) => self.保存先.try_write_panicのファイル(&行).map(|()| true),
        };
        self.write結果を知らせる(結果, &行, 通知);
    }

    fn 上限の行(&self) -> ログの1件 {
        ログの1件::from内容((self.時計を読む)(), ログの重さ::警告, self.出した場所, format_args!("上限に達したため、以後は書かない"))
    }

    fn write結果を知らせる(&self, 結果: Result<bool, ログのwriteError>, 行: &ログの1件, 通知: 書けなかったログの件数) {
        match 結果 {
            Ok(true) => (),
            Ok(false) => self.書けなかった件数.通知する件数を戻す(通知),
            Err(理由) => {
                self.書けなかった件数.失敗を数えて通知する件数を戻す(通知);
                ログの1件::from内容((self.時計を読む)(), ログの重さ::警告, self.出した場所, format_args!("ログを書けなかった: {理由}; 未保存={}件", self.書けなかった件数)).print標準エラーへ写す行();
            }
        }
        行.print標準エラーへ写す行();
    }
}

#[path = "ログの書き手def/ログの受け取り.rs"]
mod ログの受け取り;
