//! プロフィールの保存の形。

use blitz_editor_core::{リリースバージョンの番号, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 動機素データ, 区切りの素データ, 定義した区切り};
use crate::{人物のプロフィール, 改行を含まない文字列, 空でない文字列};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct プロフィール素データ {
    #[serde(rename = "リリースバージョン", skip_serializing)]
    _読み捨てるリリースバージョン: Option<IgnoredAny>, // 区切りの組のキー。組は読む前に確認済みなので、ここでは読み捨てる。
    #[serde(rename = "開発バージョン", skip_serializing)]
    _読み捨てる開発バージョン: Option<IgnoredAny>,
    #[serde(rename = "設定", skip_serializing_if = "Option::is_none")]
    設定: Option<String>,
    #[serde(rename = "口調", skip_serializing_if = "Option::is_none")]
    口調: Option<String>,
    #[serde(rename = "動機", skip_serializing_if = "Option::is_none")]
    動機: Option<動機素データ>,
    #[serde(rename = "劇薬の種", skip_serializing_if = "Option::is_none")]
    劇薬の種: Option<String>,
}

impl 区切りの素データ for プロフィール素データ {
    const 区切り: 定義した区切り = 定義した区切り::プロフィール;
    const 組: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(1));
}

impl プロフィール素データ {
    // 何も持たないプロフィールは、区切りを書かないことと同じなので、素データを作らない。
    pub(super) fn from人物のプロフィール(プロフィール: &人物のプロフィール) -> Option<Self> {
        if *プロフィール == 人物のプロフィール::default() {
            return None;
        }
        Some(Self {
            _読み捨てるリリースバージョン: None,
            _読み捨てる開発バージョン: None,
            設定: プロフィール.設定().map(|設定| 設定.文字列().to_owned()),
            口調: プロフィール.口調().map(|口調| 口調.文字列().to_owned()),
            動機: プロフィール.動機().map(動機素データ::from動機),
            劇薬の種: プロフィール.劇薬の種().map(|劇薬の種| 劇薬の種.文字列().to_owned()),
        })
    }

    pub(super) fn try_into人物のプロフィール(self) -> Result<人物のプロフィール, 人物定義のreadError> {
        let mut プロフィール = 人物のプロフィール::default();
        if let Some(設定) = self.設定 {
            プロフィール = プロフィール.with設定(空でない文字列::try_new(設定).map_err(|理由| 人物定義のreadError::from欄の値の失敗(Self::区切り, "設定", 理由))?);
        }
        if let Some(口調) = self.口調 {
            プロフィール = プロフィール.with口調(空でない文字列::try_new(口調).map_err(|理由| 人物定義のreadError::from欄の値の失敗(Self::区切り, "口調", 理由))?);
        }
        if let Some(動機) = self.動機 {
            プロフィール = プロフィール.with動機(動機.try_into動機()?);
        }
        if let Some(劇薬の種) = self.劇薬の種 {
            プロフィール = プロフィール.with劇薬の種(改行を含まない文字列::try_new(劇薬の種).map_err(|理由| 人物定義のreadError::from欄の値の失敗(Self::区切り, "劇薬の種", 理由))?);
        }
        Ok(プロフィール)
    }
}
