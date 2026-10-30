use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use blitz_file::ルートの生成Error;

use crate::ログの保存先def::ログの保存先;
use crate::ログの行::{format_panicの行, formatログの行, 標準エラーへコピーする};
use crate::起動ごとのログファイルdef::起動ごとのログファイル;
use crate::{エディターのログのパス, ログの起動Kind, ログの重さ};

/// 同期ログの受け手。実行ファイルがArcで共有し、logとpanicフックへ登録する。
pub struct ログの書き手 {
    出力: Mutex<Option<起動ごとのログファイル>>,
    保存先: ログの保存先,
    書けなかった件数: AtomicU64,
}

impl Default for ログの書き手 {
    fn default() -> Self {
        Self::new()
    }
}

impl ログの書き手 {
    /// ファイルに触らず作る。保存先を調べる前にpanicフックへ渡せる。
    pub fn new() -> Self {
        Self {
            出力: Mutex::new(None),
            保存先: ログの保存先::new(),
            書けなかった件数: AtomicU64::new(0),
        }
    }

    /// コンポジションルートが調べた保存先を、フックの登録後に1度だけ渡す。
    pub fn 保存先を渡す(&self, 保存先: Result<エディターのログのパス, ルートの生成Error>) {
        self.保存先.パスを渡す(保存先);
    }

    /// 引数を読んで決めた種類で最初の1件を書く。引数が不正なときは、未分類の起動として編集を使う。
    pub fn 起動を始める(&self, 種類: ログの起動Kind) {
        self.保存先.起動の種類を決める(種類);
        self.行を書く(&formatログの行(ログの重さ::情報, "blitz_editor", format_args!("起動: {}", 種類.文字列())));
    }

    pub(crate) fn 行を書く(&self, 行: &str) {
        let mut 出力 = self.出力.lock().unwrap_or_else(|理由| 理由.into_inner());
        self.出力へ行を書く(&mut 出力, 行);
    }

    fn 出力へ行を書く(&self, 出力: &mut Option<起動ごとのログファイル>, 行: &str) -> bool {
        let 件数 = self.書けなかった件数.swap(0, Ordering::Relaxed);
        let 行 = if 件数 == 0 {
            行.to_string()
        } else {
            format!("{} [前に書けなかったログ: {件数}件]\n", 行.trim_end_matches('\n'))
        };
        let 結果 = (|| {
            if 出力.is_none() {
                *出力 = Some(self.保存先.try_通常のファイルを用意する()?);
            }
            match 出力 {
                Some(ファイル) => ファイル.try_行を書く(&行),
                None => unreachable!("ログのファイルを作った直後には保存先が存在する"),
            }
        })();
        let 書けたか = match 結果 {
            Ok(true) => true,
            Ok(false) => {
                self.書けなかった件数.fetch_add(件数, Ordering::Relaxed);
                false
            }
            Err(理由) => {
                let 件数 = self.書けなかった件数.fetch_add(件数.saturating_add(1), Ordering::Relaxed).saturating_add(件数).saturating_add(1);
                標準エラーへコピーする(&formatログの行(ログの重さ::警告, "blitz_log", format_args!("ログを書けなかった: {理由}; 未保存={件数}件")));
                false
            }
        };
        標準エラーへコピーする(&行);
        書けたか
    }

    /// ロックを待たずにpanicを保存する。ロックの競合とpoisonでは同じ起動の別ファイルへ書く。
    pub fn panicを書き込む(&self, 内容: &std::panic::PanicHookInfo<'_>) {
        let ロック = self.出力.try_lock();
        let 行 = format_panicの行(内容);
        if let Ok(mut 出力) = ロック
            && self.出力へ行を書く(&mut 出力, &行)
        {
            return;
        }
        let 件数 = self.書けなかった件数.swap(0, Ordering::Relaxed);
        let 行 = format!("{} [前に書けなかったログ: {件数}件]\n", 行.trim_end_matches('\n'));
        let 結果 = self.保存先.try_panicの行を書く(&行);
        if let Err(理由) = 結果 {
            let 件数 = self.書けなかった件数.fetch_add(件数.saturating_add(1), Ordering::Relaxed).saturating_add(件数).saturating_add(1);
            標準エラーへコピーする(&formatログの行(ログの重さ::警告, "blitz_log", format_args!("panicを書けなかった: {理由}; 未保存={件数}件")));
        }
        標準エラーへコピーする(&行);
    }
}
#[path = "ログの書き手def/logの受け取り.rs"]
mod logの受け取り;
