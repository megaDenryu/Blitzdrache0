use std::fmt;
use std::io::Write;
use std::panic::PanicHookInfo;
use std::time::SystemTime;

use crate::書けなかったログの件数def::書けなかったログの件数;
use crate::{ログの重さ, 協定世界時の時刻};

/// 文中の改行を置換し、末尾の改行を1つに保つログの1件。
pub struct ログの1件(String);

impl ログの1件 {
    /// 呼び出し側の時刻・重さ・出した場所・文から1件を組み立てる。
    pub fn from内容(時刻: SystemTime, 重さ: ログの重さ, 場所: &str, 文: fmt::Arguments<'_>) -> Self {
        let 時刻 = match 協定世界時の時刻::try_from時刻(時刻) {
            Ok(時刻) => 時刻.文字列(),
            Err(理由) => format!("時刻取得失敗({理由})"),
        };
        Self(format!("{時刻} {重さ} {} {}\n", 改行を取り除く(場所), 改行を取り除く(&文.to_string())))
    }

    pub(crate) fn panicの1件を組み立てる(時刻: SystemTime, 場所: &str, 内容: &PanicHookInfo<'_>) -> Self {
        let スレッド = std::thread::current();
        let 名前 = スレッド.name().unwrap_or("名前なし");
        let 文 = 内容
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| 内容.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("文字列ではないpanicの内容");
        let バックトレース = std::backtrace::Backtrace::force_capture();
        Self::from内容(時刻, ログの重さ::エラー, 場所, format_args!("{文}; 場所={:?}; スレッド={名前}; バックトレース={バックトレース}", 内容.location()))
    }

    #[must_use]
    pub(crate) fn with書けなかった件数(self, 件数: &書けなかったログの件数) -> Self {
        if 件数.零か() {
            self
        } else {
            Self(format!("{} [前に書けなかったログ: {件数}件]\n", self.0.trim_end_matches('\n')))
        }
    }

    pub(crate) fn try_writeファイル(&self, ファイル: &mut std::fs::File) -> std::io::Result<()> {
        ファイル.write_all(self.0.as_bytes())?;
        ファイル.flush()
    }

    pub(crate) fn try_write_panicのファイル(&self, ファイル: &mut std::fs::File) -> std::io::Result<()> {
        let 区切った内容 = format!("--- panic ---\n{}", self.0);
        ファイル.write_all(区切った内容.as_bytes())?;
        ファイル.flush()
    }

    pub(crate) fn try_バイト数(&self) -> Result<u64, std::io::Error> {
        u64::try_from(self.0.len()).map_err(std::io::Error::other)
    }

    /// ファイルと同じ行を標準エラー出力へ写す。端末に書けない場合もpanicしない。
    pub fn print標準エラーへ写す行(&self) {
        let _ = std::io::stderr().write_all(self.0.as_bytes());
    }
}

fn 改行を取り除く(文: &str) -> String {
    文.replace('\r', "\\r").replace('\n', "\\n").replace('\u{0085}', "\\u0085").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")
}
