//! 通信で運ぶ、プロジェクトフォルダーからの相対パスの表記。確かめる前の文字列であり、要求の受け手が道具の拡張子を知ってから、層3の開いているファイルの管理が `プロジェクトフォルダーからの相対パス` へ確かめて読む。
//! 層3は serde を持たないため、層3の `プロジェクトフォルダーからの相対パス` を通信へ出すときは、この型へ写す(`from相対パス`)。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトフォルダーからの相対パス;
use serde::{Deserialize, Serialize};

/// プロジェクトフォルダーからの相対パスの表記とは、ブラウザと Web の契約がやり取りする、プロジェクトフォルダーからの相対パスを斜線で区切って書いた文字列のことである。確かめる前であり、プロジェクトフォルダーの外を指しうる。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct プロジェクトフォルダーからの相対パスの表記(String);

impl M不変Data for プロジェクトフォルダーからの相対パスの表記 {}
impl MValueObject for プロジェクトフォルダーからの相対パスの表記 {}

impl プロジェクトフォルダーからの相対パスの表記 {
    /// 文字列を表記として包む。確かめは層3の `プロジェクトフォルダーからの相対パス::try_from斜線で区切った表記` が行う。
    pub fn new(表記: &str) -> Self {
        Self(表記.to_string())
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }

    /// 層3のプロジェクトフォルダーからの相対パスを、斜線で区切った表記へ写す。
    pub fn from相対パス(相対パス: &プロジェクトフォルダーからの相対パス) -> Self {
        Self(相対パス.to斜線で区切った表記())
    }
}

impl fmt::Display for プロジェクトフォルダーからの相対パスの表記 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}
