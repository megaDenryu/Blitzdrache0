use std::fmt;
use std::io::Write;
use std::panic::PanicHookInfo;

use crate::通知するログの件数def::通知するログの件数;
use crate::{ログの出力元, ログの重要度};

pub(crate) const 上限の通知の文: &str = "上限に達したため、以後は書かない";
const 符号なし64ビット整数の最大桁数: usize = 20;
const 時刻失敗の前置き: &str = "時刻取得失敗(1970年より";
const 時刻失敗の後置き: &str = "秒前)";

/// @explain 文中の改行を置換し、末尾の改行を1つに保つログの1件。
pub struct ログの1件(String);

impl ログの1件 {
    /// @explain 出力元の時計・場所と、重さ・文から1件を組み立てる。時刻は地域の時刻に時差を添えて書く。
    pub fn from内容(出力元: &ログの出力元, 重さ: ログの重要度, 文: fmt::Arguments<'_>) -> Self {
        let 時刻 = match 出力元.try_今の地域の時刻() {
            Ok(時刻) => 時刻.表示の文字列(),
            Err(理由) => format!("{時刻失敗の前置き}{}{時刻失敗の後置き}", 理由.duration().as_secs()),
        };
        Self(format!("{時刻} {重さ} {} {}\n", 出力元.場所().文字列(), 改行を取り除く(&文.to_string())))
    }

    pub(crate) fn from_panicの内容(出力元: &ログの出力元, 内容: &PanicHookInfo<'_>) -> Self {
        let スレッド = std::thread::current();
        let 名前 = スレッド.name().unwrap_or("名前なし");
        let 文 = 内容
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| 内容.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("文字列ではないpanicの内容");
        let バックトレース = std::backtrace::Backtrace::force_capture();
        Self::from内容(出力元, ログの重要度::エラー, format_args!("{文}; 場所={:?}; スレッド={名前}; バックトレース={バックトレース}", 内容.location()))
    }

    #[must_use]
    pub(crate) fn with書けなかった件数(self, 件数: 通知するログの件数) -> Self {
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

    pub(crate) fn try_calcバイト数(&self) -> Result<u64, std::io::Error> {
        u64::try_from(self.0.len()).map_err(std::io::Error::other)
    }

    pub(crate) fn try_calc上限の通知の予約バイト数(出力元: &ログの出力元) -> std::io::Result<u64> {
        // @contract u64秒から作る地域の時刻の表記(年は最大12桁、時差込みで約34バイト)も、最大20桁の秒数を付ける時刻失敗の表記より短い。
        let 固定部分 = 符号なし64ビット整数の最大桁数 + 時刻失敗の前置き.len() + 時刻失敗の後置き.len() + " 警告  \n".len() + 上限の通知の文.len();
        let 場所の長さ = u64::try_from(出力元.場所().文字列().len()).map_err(std::io::Error::other)?;
        Ok(場所の長さ.saturating_add(u64::try_from(固定部分).map_err(std::io::Error::other)?))
    }

    /// @contract ファイルと同じログの1件を標準エラー出力へ写す。端末に書けない場合もpanicしない。
    pub fn print標準エラーへ写すログの1件(&self) {
        let _ = std::io::stderr().write_all(self.0.as_bytes());
    }
}

fn 改行を取り除く(文: &str) -> String {
    文.replace('\r', "\\r").replace('\n', "\\n").replace('\u{0085}', "\\u0085").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")
}
