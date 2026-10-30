use std::fmt;
use std::io::Write;
use std::panic::PanicHookInfo;

use crate::{ログの重さ, 協定世界時の時刻};

pub(crate) fn formatログの行(重さ: ログの重さ, 場所: &str, 文: fmt::Arguments<'_>) -> String {
    let 時刻 = match 協定世界時の時刻::try_いまを読む() {
        Ok(時刻) => 時刻.文字列(),
        Err(理由) => format!("時刻取得失敗({理由})"),
    };
    format!("{時刻} {重さ} {} {}\n", 改行を取り除く(場所), 改行を取り除く(&文.to_string()))
}

fn 改行を取り除く(文: &str) -> String {
    文.replace('\r', "\\r").replace('\n', "\\n").replace('\u{0085}', "\\u0085").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")
}

pub(crate) fn 標準エラーへコピーする(行: &str) {
    let _ = std::io::stderr().write_all(行.as_bytes());
}

pub(crate) fn format_panicの行(内容: &PanicHookInfo<'_>) -> String {
    let スレッド = std::thread::current();
    let 名前 = スレッド.name().unwrap_or("名前なし");
    let 文 = 内容
        .payload()
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| 内容.payload().downcast_ref::<String>().map(String::as_str))
        .unwrap_or("文字列ではないpanicの内容");
    let バックトレース = std::backtrace::Backtrace::force_capture();
    formatログの行(ログの重さ::誤り, "panic", format_args!("{文}; 場所={:?}; スレッド={名前}; バックトレース={バックトレース}", 内容.location()))
}
