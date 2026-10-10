//! 由来ファイルから読み出した採取の旗の1行。所有するのは読み出し元のパスと旗の行の本文であり、
//! 欄を読む操作をこの型のメソッドにする。受け取るのは欄の前置き、返すのは読み取った入切である。
//!
//! パスを本文と一緒に持つのは、欄が読めなかったときに「どのファイルを採り直せばよいか」を破れが名指すためである。
//! 本文だけを自由関数へ配ると、破れの文面がどの採取の話なのかを言えなくなる。

use blitz_file::絶対ファイルパス;

use super::on_off::入切の文字列を読む;
use super::旗の行の前置き;
use crate::distant_view::error::採取の読み取りError;
use crate::verify::遠景の検収のパス;

pub(super) struct 採取の旗の行 {
    パス: 絶対ファイルパス,
    本文: String,
}

impl 採取の旗の行 {
    pub(super) fn try_由来ファイルから読み出す(置き場: &遠景の検収のパス, 名前: &str) -> Result<Self, 採取の読み取りError> {
        let パス = 置き場.由来(&名前.to_string()).map_err(|理由| 採取の読み取りError::名前をファイル名にできない { 名前: 名前.to_string(), 理由 })?;
        let 内容 = パス.try_文字列として読む().map_err(|誤り| 採取の読み取りError::ファイルを読めなかった { パス: パス.clone(), 誤り })?;
        let 本文 = 内容
            .lines()
            .find_map(|行| 行.strip_prefix(旗の行の前置き))
            .ok_or_else(|| 採取の読み取りError::採取の旗の行が無い { パス: パス.clone() })?
            .to_string();
        Ok(Self { パス, 本文 })
    }

    pub(super) fn try_入切を読む(&self, 前置き: &'static str) -> Result<bool, 採取の読み取りError> {
        let 文字列 = self
            .本文
            .split_whitespace()
            .find_map(|語| 語.strip_prefix(前置き))
            .ok_or_else(|| 採取の読み取りError::採取の旗に欄が無い { パス: self.パス.clone(), 欄: 前置き })?;
        入切の文字列を読む(文字列).ok_or_else(|| 採取の読み取りError::採取の旗の欄が入でも切でもない {
            パス: self.パス.clone(),
            欄: 前置き,
            文字列: 文字列.to_string(),
        })
    }

    /// 欄が無ければ記録が無いものとして返す。欄を足す前に採った由来がそれであり、その欄を実際に要る段だけが
    /// 失敗にできるようにする。欄はあるのに文字列が不正なら、記録が無いのと同じには扱わず失敗にする。
    pub(super) fn try_記録があれば入切を読む(&self, 前置き: &'static str) -> Result<Option<bool>, 採取の読み取りError> {
        if !self.本文.split_whitespace().any(|語| 語.starts_with(前置き)) {
            return Ok(None);
        }
        self.try_入切を読む(前置き).map(Some)
    }
}
