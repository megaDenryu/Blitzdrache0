//! @explain @purpose コード健康診断のログのファイル名とは、`<ブランチ名>_<先端の短いハッシュ>_<yyyyMMdd-HHmmss>`に
//! 拡張子を付けた文字列のことである。ブランチから切り離された状態(detached HEAD)ではブランチ名が無いため、先端の短いハッシュから始まる文字列になる。
//!
//! ブランチと先端を道具がgitへ問い合わせて読むのは、呼び出し側に名前を書かせると書き忘れと取り違えを道具が止められない
//! ためである。ブランチの名前の`/`を`-`へ置き換えるのは、その文字列がパスの区切りとして解釈されるのを防ぐためである。

use std::process::Command;

use super::コード健康診断の実行error::コード健康診断の実行Error;
use blitz_file::絶対ファイルパス;
use blitz_log::協定世界時の時刻;

const ブランチ名を読む引数: &str = "--abbrev-ref";
const 先端の短いハッシュを読む引数: &str = "--short";
const 先端の完全なハッシュを読む引数: &str = "--verify";

/// @external @explain ブランチから切り離された状態(detached HEAD)のときにgitがブランチ名として返す文字列。ブランチ名ではないため、接頭辞に使わない。
const 切り離した状態の答え: &str = "HEAD";

/// @contract @coupled ログのファイルの拡張子。同じ秒の2本目以降へ差し込む連番の位置がこの文字列の手前であるため、この型が正本を持つ。
const ログの拡張子: &str = ".log";

pub struct コード健康診断のログのファイル名 {
    拡張子を除く文字列: String,
}

impl コード健康診断のログのファイル名 {
    pub fn try_fromブランチと先端と時刻() -> Result<Self, コード健康診断の実行Error> {
        let ブランチ名の接頭辞 = ブランチ名を接頭辞にする(&try_ブランチまたは先端をgitから読む(ブランチ名を読む引数)?);
        let 先端の短いハッシュ = try_ブランチまたは先端をgitから読む(先端の短いハッシュを読む引数)?;
        let 時刻 = 協定世界時の時刻::try_from時刻(std::time::SystemTime::now()).map_err(|_| コード健康診断の実行Error::時計が1970年より前を指している)?.文字列();
        Ok(Self {
            拡張子を除く文字列: format!("{ブランチ名の接頭辞}{先端の短いハッシュ}_{時刻}"),
        })
    }

    /// @explain @contract @see 同じブランチ・同じ先端・同じ秒に始まった実行どうしを区別する文字列。1本目はissue #82が決めた形をそのまま保ち、
    /// 2本目からは拡張子の手前へ`-2`・`-3`を差し込む。パスを組み立てるメソッドではない。パスは`コード健康診断のログ保存先`が組む。
    pub fn 何本目かで区別する文字列(&self, 何本目: u32) -> String {
        let Self { 拡張子を除く文字列 } = self;
        if 何本目 <= 1 {
            return format!("{拡張子を除く文字列}{ログの拡張子}");
        }
        format!("{拡張子を除く文字列}-{何本目}{ログの拡張子}")
    }

    /// @explain @purpose ファイルがログのファイルか。拡張子の正本をこの型が持つため、ログを整理する側は拡張子の文字列を写さずにこれを呼ぶ。
    pub fn ログのファイルか(ファイル: &絶対ファイルパス) -> bool {
        ファイル.名前の表記().ends_with(ログの拡張子)
    }

    /// @purpose テストが文字列を直に決めるための入口。gitと時計へ問い合わせずに名前を固定できるようにする。
    #[cfg(test)]
    pub fn from拡張子を除く文字列(拡張子を除く文字列: &str) -> Self {
        Self {
            拡張子を除く文字列: 拡張子を除く文字列.to_string(),
        }
    }
}

/// @explain 時間の履歴の行へ書く、先端の完全なハッシュ。
pub(super) fn try_先端のハッシュを読む() -> Result<String, コード健康診断の実行Error> {
    try_ブランチまたは先端をgitから読む(先端の完全なハッシュを読む引数)
}

/// @external @explain `git rev-parse <引数> HEAD`の答えを1行として読む。引数でブランチ名・先端の短いハッシュ・先端の完全なハッシュのどれを読むかを選ぶ。
fn try_ブランチまたは先端をgitから読む(引数: &'static str) -> Result<String, コード健康診断の実行Error> {
    let 結果 = Command::new("git")
        .args(["rev-parse", 引数, "HEAD"])
        .output()
        .map_err(|エラー| コード健康診断の実行Error::ブランチまたは先端を読めなかった { 問い合わせ: 引数, エラー })?;
    if !結果.status.success() {
        return Err(コード健康診断の実行Error::ブランチまたは先端の問い合わせが失敗した {
            問い合わせ: 引数,
            標準エラー: String::from_utf8_lossy(&結果.stderr).trim().to_string(),
        });
    }
    Ok(String::from_utf8_lossy(&結果.stdout).trim().to_string())
}

/// @external @purpose @explain gitが返したブランチ名を、ファイル名の接頭辞にする。ブランチから切り離された状態では接頭辞を空にする。
/// ビルド専用のチェックアウトは依頼された先端を切り離して置くため、`HEAD`という表記が名前に残ると
/// どのブランチのコード健康診断だったのか読めない名前が並ぶ。
fn ブランチ名を接頭辞にする(gitの答え: &str) -> String {
    if gitの答え == 切り離した状態の答え {
        return String::new();
    }
    format!("{}_", gitの答え.replace('/', "-"))
}
