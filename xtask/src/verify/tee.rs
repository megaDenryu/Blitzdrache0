//! @purpose @explain @contract @see 端末とログの両方へ同じ流れを流す出力係。ログが一次の記録であり、端末はその複製先である。
//! 依存であるログの書き込み先と端末への複製係をコンストラクタで保持し、流す仕事をメソッドで公開する操作サービスである。
//!
//! 子プロセスの出力を溜めてから吐く形(`output()`)を採らないのは、テストのように長い段で端末が数分無音になるためである。
//! 標準出力と標準エラーを別のスレッドで読むのは、片方の管が満杯になって子プロセスが書き込みで止まるのを防ぐためである。
//! 1つの塊を書くたびに掃き出すのは、段の途中でコード健康診断が落ちてもそこまでの出力がログに残るようにするためである。
//! ログへ先に書いてから端末へ複製するのは、端末が壊れてもログの記録が欠けないようにするためである。参照: PR #83のレビュー

#[path = "tee/端末への複製.rs"]
mod 端末への複製;

#[path = "tee/溜めた出力.rs"]
mod 溜めた出力;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "tee/端末の失敗tests.rs"]
mod 端末の失敗tests;

use blitz_file::{ファイルの開き方, 絶対ファイルパス};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::Mutex;

use super::コード健康診断の実行error::コード健康診断の実行Error;
use 端末への複製::{端末の流れKind, 端末への複製係};

pub struct 端末とログの両方へ流す出力係 {
    ログの書き込み先: Mutex<Box<dyn Write + Send>>,
    端末への複製: 端末への複製係,
}

impl 端末とログの両方へ流す出力係 {
    /// @purpose @coupled @contract 書き足す形で開き、切り詰めないのは、このパスを`コード健康診断のログ保存先`が空のファイルを作って既に押さえているためである。
    /// 切り詰める形で開くと、押さえた側が一意にした意味が失われ、押さえの後に何かが書いた中身を消す経路が残る。
    pub fn try_ログのファイルを開く(パス: &絶対ファイルパス) -> Result<Self, コード健康診断の実行Error> {
        let ファイル = ファイルの開き方::書き足す形.try_開く(パス).map_err(|エラー| コード健康診断の実行Error::ログのファイルを開けなかった { パス: パス.clone(), エラー })?;
        Ok(Self::from書き込み先(Box::new(ファイル), 端末への複製係::本物の端末へ複製する()))
    }

    pub fn from書き込み先(ログの書き込み先: Box<dyn Write + Send>, 端末への複製: 端末への複製係) -> Self {
        Self {
            ログの書き込み先: Mutex::new(ログの書き込み先),
            端末への複製,
        }
    }

    pub fn try_標準出力へ行を流す(&self, 行: &str) -> Result<(), コード健康診断の実行Error> {
        self.try_両方へ書く(&端末の流れKind::標準出力, format!("{行}\n").as_bytes())
    }

    pub fn try_標準エラーへ行を流す(&self, 行: &str) -> Result<(), コード健康診断の実行Error> {
        self.try_両方へ書く(&端末の流れKind::標準エラー, format!("{行}\n").as_bytes())
    }

    /// @contract @explain 端末への複製が破れたまま終わったかを、最初の破れの説明で答える。呼び出し側はこれが答えたら結末を失敗にする。
    pub fn 端末への複製の破れ(&self) -> Option<String> {
        self.端末への複製.破れの説明()
    }

    /// @contract @explain 子プロセスを起動し、その標準出力と標準エラーを1バイトも落とさず流す。返すのは段が成功したかである。
    pub fn try_子プロセスの出力を流す(&self, 命令: &mut Command) -> Result<bool, コード健康診断の実行Error> {
        let mut 子 = 命令.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(コード健康診断の実行Error::段の子プロセスを起動できなかった)?;
        let 標準出力 = 子.stdout.take().ok_or(コード健康診断の実行Error::段の子プロセスの出力の管が開かなかった)?;
        let 標準エラー = 子.stderr.take().ok_or(コード健康診断の実行Error::段の子プロセスの出力の管が開かなかった)?;
        let 流し切った結果 = std::thread::scope(|範囲| {
            let 出力側 = 範囲.spawn(|| self.try_管を最後まで流す(標準出力, &端末の流れKind::標準出力));
            let エラー側 = 範囲.spawn(|| self.try_管を最後まで流す(標準エラー, &端末の流れKind::標準エラー));
            try_スレッドの結末を畳む(出力側.join()).and(try_スレッドの結末を畳む(エラー側.join()))
        });
        流し切った結果?;
        let 終了状態 = 子.wait().map_err(コード健康診断の実行Error::段の終了を待てなかった)?;
        Ok(終了状態.success())
    }

    /// @purpose @explain @contract ログへ書けなくなった後も管を読み続けて中身を捨てるのは、読むのをやめると子プロセスが管の満杯で書き込みに止まり、
    /// `wait`が返らなくなるためである。返すのは最初の破れであり、後から起きた破れでそれを上書きしない。
    fn try_管を最後まで流す(&self, mut 読み元: impl Read, 種別: &端末の流れKind) -> Result<(), コード健康診断の実行Error> {
        let mut 緩衝 = [0_u8; 8192];
        let mut 最初の破れ: Option<コード健康診断の実行Error> = None;
        loop {
            let 読めた長さ = match 読み元.read(&mut 緩衝) {
                Ok(長さ) => 長さ,
                Err(誤り) => return Err(最初の破れ.unwrap_or(コード健康診断の実行Error::段の出力を読めなかった(誤り))),
            };
            if 読めた長さ == 0 {
                return 最初の破れ.map_or(Ok(()), Err);
            }
            if 最初の破れ.is_none() {
                最初の破れ = self.try_両方へ書く(種別, &緩衝[..読めた長さ]).err();
            }
        }
    }

    /// @purpose @contract @explain ログへ先に書き、その後で端末へ複製する。端末が初めて破れたことはログへ1行として残す。
    /// 端末の破れでこの仕事を失敗させないのは、失敗させると管を読む輪が止まり、子プロセスが管の満杯で止まるためである。
    fn try_両方へ書く(&self, 種別: &端末の流れKind, 塊: &[u8]) -> Result<(), コード健康診断の実行Error> {
        self.try_ログへ書く(塊)?;
        let Some(説明) = self.端末への複製.複製して初めての破れだけを返す(種別, 塊) else {
            return Ok(());
        };
        self.try_ログへ書く(format!("[xtask] 端末への複製が破れたため複製を止めた: {説明}\n").as_bytes())
    }

    fn try_ログへ書く(&self, 塊: &[u8]) -> Result<(), コード健康診断の実行Error> {
        let mut 書き先 = self.ログの書き込み先.lock().unwrap_or_else(|毒| 毒.into_inner());
        書き先.write_all(塊).map_err(コード健康診断の実行Error::ログへ書けなかった)?;
        書き先.flush().map_err(コード健康診断の実行Error::ログへ書けなかった)
    }
}

/// @explain スレッドが自分の中で落ちた場合と、流す途中で落ちた場合を1つの結末へ畳む。
fn try_スレッドの結末を畳む(結末: std::thread::Result<Result<(), コード健康診断の実行Error>>) -> Result<(), コード健康診断の実行Error> {
    結末.unwrap_or(Err(コード健康診断の実行Error::段の出力を流すスレッドが落ちた))
}
