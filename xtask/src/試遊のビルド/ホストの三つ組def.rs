//! ホストの三つ組: いま動いている rustc の機械の三つ組(例: x86_64-pc-windows-msvc)。開発中のビルドは `--target` にこれを渡して、ふだんのビルドと成果物を分ける。
//!
//! `rustc -vV` の `host:` の行から読む。三つ組の文字列を持つのはこの型だけであり、cargo の引数と rustc の問い合わせの2つの境界でだけ文字列へ戻す。

use std::ffi::OsStr;
use std::fmt;
use std::process::Command;

use super::外部の道具の呼び出しdef::外部の道具の呼び出し;
use super::外部の道具の呼び出しerrordef::外部の道具の呼び出しError;

const 道具の名前: &str = "rustc -vV";
const ホストの行の前置き: &str = "host: ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ホストの三つ組(String);

impl ホストの三つ組 {
    /// `rustc -vV` の `host:` の行から読む。行が無いか、三つ組の形でなければ断る。
    pub(super) fn try_rustcから読む() -> Result<Self, 外部の道具の呼び出しError> {
        let mut 命令 = Command::new("rustc");
        命令.arg("-vV");
        let 出力 = 外部の道具の呼び出し::new(道具の名前, 命令).try_標準出力を読む()?;
        let 三つ組 = 出力.lines().find_map(|行| 行.strip_prefix(ホストの行の前置き)).map(str::trim).filter(|三つ組| Self::受けられる形か(三つ組));
        三つ組.map(|三つ組| Self(三つ組.to_string())).ok_or_else(|| 外部の道具の呼び出しError::出力を読めない {
            道具: 道具の名前,
            事由: format!("`{ホストの行の前置き}` で始まる行が無いか、三つ組の形でない:\n{出力}"),
        })
    }

    fn 受けられる形か(三つ組: &str) -> bool {
        !三つ組.is_empty() && 三つ組.chars().all(|字| 字.is_ascii_alphanumeric() || 字 == '-' || 字 == '_' || 字 == '.')
    }
}

impl AsRef<OsStr> for ホストの三つ組 {
    fn as_ref(&self) -> &OsStr {
        OsStr::new(&self.0)
    }
}

impl fmt::Display for ホストの三つ組 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き手.write_str(&self.0)
    }
}
