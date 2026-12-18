//! @explain @coupled @contract 物語帳の保存の形の全体。移植元の `物語帳.ron` のバージョン2と同じ RON である。
//!
//! 読むときは、まずバージョンの組だけを読み、読み書きする組と違えば断る。書くときは、移植元と同じ整形の設定(改行を LF に固定する)で書き、末尾に改行を1つ置く。
//! 保存の形の素データはこのクレートの中に閉じ、通信に使わない。開発バージョンを上げるときに書き換えるのは、この素データの型と変換だけである。

use blitz_editor_core::{リリースバージョンの番号, 保存の内容, 保存の形のバージョン, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};

use super::{登場人物素データ, 章素データ};
use crate::{改訂番号, 物語帳, 物語帳のreadError, 物語帳の確認Error};

// @contract @coupled このクレートが読み書きする保存の形のバージョン。開発バージョン2は移植元のバージョン2の番号であり、振り直さない。
const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(2));

// @coupled @contract 欄の名前と並び順は移植元の保存の形と同じである。2つの一覧の欄は移植元のキー名のまま保存の形へ書く。
// 開発バージョンのキーは移植元の `版` のまま保つ。リリースバージョンは0のあいだ書かず、移植元の物語帳を読んで保存すると1バイトも変わらない。
#[derive(Serialize, Deserialize)]
pub(super) struct 物語帳素データ {
    #[serde(default, skip_serializing_if = "リリースバージョンは0か")]
    リリースバージョン: u32,
    #[serde(rename = "版")]
    開発バージョン: u32,
    改訂: u32,
    #[serde(rename = "登場人物一覧")]
    登場人物list: Vec<登場人物素データ>,
    #[serde(rename = "章一覧")]
    章list: Vec<章素データ>,
}

fn リリースバージョンは0か(番号: &u32) -> bool {
    *番号 == 0
}

// @explain 組だけを先に読むための見出し。ほかの欄は読み捨てる。
#[derive(Deserialize)]
struct バージョンの見出し {
    #[serde(default)]
    リリースバージョン: u32,
    #[serde(rename = "版")]
    開発バージョン: u32,
}

impl 物語帳素データ {
    pub(super) fn from物語帳(物語帳: &物語帳) -> Self {
        Self {
            リリースバージョン: 読み書きするバージョン.書き込むバージョン().リリースバージョン().番号(),
            開発バージョン: 読み書きするバージョン.書き込むバージョン().開発バージョン().番号(),
            改訂: 物語帳.改訂().通し番号(),
            登場人物list: 物語帳.登場人物list().iter().map(登場人物素データ::from登場人物).collect(),
            章list: 物語帳.章list().iter().map(章素データ::from章).collect(),
        }
    }

    pub(super) fn try_into物語帳(self) -> Result<物語帳, 物語帳の確認Error> {
        let 登場人物list = self.登場人物list.into_iter().map(登場人物素データ::try_into登場人物).collect::<Result<Vec<_>, _>>()?;
        let 章list = self.章list.into_iter().map(章素データ::try_into章).collect::<Result<Vec<_>, _>>()?;
        物語帳::try_new(改訂番号::new(self.改訂), 登場人物list, 章list)
    }

    // @coupled 注意: 整形の設定を変えると、移植元の物語帳を保存したときにバイト列が変わる。
    pub(super) fn to保存の内容(&self) -> 保存の内容 {
        let 設定 = PrettyConfig::new().new_line("\n");
        let mut 本文 = ron::ser::to_string_pretty(self, 設定).unwrap_or_else(|理由| panic!("物語帳素データは RON へ整形できる(整形に失敗したのはバグである): {理由}"));
        if !本文.ends_with('\n') {
            本文.push('\n');
        }
        保存の内容::new(本文.into_bytes())
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, 物語帳のreadError> {
        let 見出し: バージョンの見出し = ron::de::from_bytes(バイト列)?;
        let 読んだバージョン = 保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(見出し.リリースバージョン), 開発バージョンの番号::from番号(見出し.開発バージョン));
        読み書きするバージョン.check読み込み可能(読んだバージョン)?;
        Ok(ron::de::from_bytes(バイト列)?)
    }
}
