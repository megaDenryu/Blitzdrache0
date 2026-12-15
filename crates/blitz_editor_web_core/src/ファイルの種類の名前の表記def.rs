//! 通信で運ぶ、層3のファイルの種類の名前の表記。道具の通信の変換を持たない種類(プレハブ・タイムラインなど)を、ブラウザへ名指すために使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::ファイルの種類の名前;
use serde::{Deserialize, Serialize};

/// ファイルの種類の名前の表記とは、ブラウザと Web の契約がやり取りする、層3のファイルの種類の名前を書いた文字列のことである。道具の種類の名前と違い、道具の通信の変換があるとは限らない。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct ファイルの種類の名前の表記(String);

impl M不変Data for ファイルの種類の名前の表記 {}
impl MValueObject for ファイルの種類の名前の表記 {}

impl ファイルの種類の名前の表記 {
    /// 層3のファイルの種類の名前を、通信の表記へ写す。
    pub fn fromファイルの種類の名前(名前: &ファイルの種類の名前) -> Self {
        Self(名前.鍵の表記().to_owned())
    }
}
