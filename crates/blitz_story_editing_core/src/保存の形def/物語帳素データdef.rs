//! 物語帳の保存の形の全体。移植元の `物語帳.ron` の版2と同じ RON である。
//!
//! 読むときは、まず版だけを読み、読める版でなければ断る。書くときは、移植元と同じ整形の設定(改行を LF に固定する)で書き、末尾に改行を1つ置く。
//! 保存の形の素データはこのクレートの中に閉じ、通信に使わない。版を上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{保存の内容, 保存の形の版の番号, 読める保存の形の版の範囲};
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};

use super::{登場人物素データ, 章素データ};
use crate::{改訂, 物語帳, 物語帳のreadError, 物語帳の確認Error};

// このクレートが読める保存の形の版の範囲。保存は常に最新の版で書く。版2は移植元の版の番号であり、振り直さない。
const 読める版: 読める保存の形の版の範囲 = 読める保存の形の版の範囲::new(保存の形の版の番号::new(2), 保存の形の版の番号::new(2));

// 欄の名前と並びは移植元の保存の形と同じである。2つの並びの欄は移植元の綴りのまま保存の形へ書く。
#[derive(Serialize, Deserialize)]
pub(super) struct 物語帳素データ {
    版: u32,
    改訂: u32,
    #[serde(rename = "登場人物一覧")]
    登場人物list: Vec<登場人物素データ>,
    #[serde(rename = "章一覧")]
    章list: Vec<章素データ>,
}

// 版だけを先に読むための見出し。ほかの欄は読み捨てる。
#[derive(Deserialize)]
struct 版の見出し {
    版: u32,
}

impl 物語帳素データ {
    pub(super) fn from物語帳(帳: &物語帳) -> Self {
        Self {
            版: 読める版.最新の版().番号(),
            改訂: 帳.改訂().通し番号(),
            登場人物list: 帳.登場人物list().iter().map(登場人物素データ::from登場人物).collect(),
            章list: 帳.章list().iter().map(章素データ::from章).collect(),
        }
    }

    pub(super) fn try_into物語帳(self) -> Result<物語帳, 物語帳の確認Error> {
        let 登場人物list = self.登場人物list.into_iter().map(登場人物素データ::try_into登場人物).collect::<Result<Vec<_>, _>>()?;
        let 章list = self.章list.into_iter().map(章素データ::try_into章).collect::<Result<Vec<_>, _>>()?;
        物語帳::try_new(改訂::new(self.改訂), 登場人物list, 章list)
    }

    // 注意: 整形の設定を変えると、移植元の物語帳を保存したときにバイトの並びが変わる。
    pub(super) fn to保存の内容(&self) -> 保存の内容 {
        let 設定 = PrettyConfig::new().new_line("\n");
        let mut 本文 = ron::ser::to_string_pretty(self, 設定).unwrap_or_else(|理由| panic!("物語帳素データは RON へ整形できる(整形に失敗したのはバグである): {理由}"));
        if !本文.ends_with('\n') {
            本文.push('\n');
        }
        保存の内容::new(本文.into_bytes())
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, 物語帳のreadError> {
        let 見出し: 版の見出し = ron::de::from_bytes(バイト列)?;
        読める版.check読める版(保存の形の版の番号::new(見出し.版))?;
        Ok(ron::de::from_bytes(バイト列)?)
    }
}
