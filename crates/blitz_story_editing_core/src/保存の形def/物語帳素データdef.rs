//! バージョンの組を先に確認してから、保存した中身を読む。

use blitz_editor_core::{保存の内容, 保存の形のバージョン, 読み書きする保存の形のバージョン};
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};

use super::{登場人物素データ, 章素データ};
use crate::{改訂, 物語帳, 物語帳の検証Error, 物語帳の読み込みError};

const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::new(保存の形のバージョン::new(0, 0));

// 登場人物一覧と章一覧は、物語帳の中身を並べる欄である。
#[derive(Serialize, Deserialize)]
pub(super) struct 物語帳素データ {
    リリースバージョン: u32,
    開発バージョン: u32,
    改訂: u32,
    #[serde(rename = "登場人物一覧")]
    登場人物list: Vec<登場人物素データ>,
    #[serde(rename = "章一覧")]
    章list: Vec<章素データ>,
}

#[derive(Deserialize)]
struct バージョンの見出し {
    リリースバージョン: u32,
    開発バージョン: u32,
}

impl 物語帳素データ {
    pub(super) fn from物語帳(帳: &物語帳) -> Self {
        Self {
            リリースバージョン: 読み書きするバージョン.バージョン().リリースバージョン(),
            開発バージョン: 読み書きするバージョン.バージョン().開発バージョン(),
            改訂: 帳.改訂().通し番号(),
            登場人物list: 帳.登場人物list().iter().map(登場人物素データ::from登場人物).collect(),
            章list: 帳.章list().iter().map(章素データ::from章).collect(),
        }
    }

    pub(super) fn try_into物語帳(self) -> Result<物語帳, 物語帳の検証Error> {
        let 登場人物list = self.登場人物list.into_iter().map(登場人物素データ::try_into登場人物).collect::<Result<Vec<_>, _>>()?;
        let 章list = self.章list.into_iter().map(章素データ::try_into章).collect::<Result<Vec<_>, _>>()?;
        物語帳::try_new(改訂::new(self.改訂), 登場人物list, 章list)
    }

    // 改行をLFに固定し、保存する環境による差を避ける。
    pub(super) fn to保存の内容(&self) -> 保存の内容 {
        let 設定 = PrettyConfig::new().new_line("\n");
        let mut 本文 = ron::ser::to_string_pretty(self, 設定).unwrap_or_else(|理由| panic!("物語帳素データは RON へ整形できる(整形に失敗したのはバグである): {理由}"));
        if !本文.ends_with('\n') {
            本文.push('\n');
        }
        保存の内容::new(本文.into_bytes())
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, 物語帳の読み込みError> {
        let 見出し: バージョンの見出し = ron::de::from_bytes(バイト列)?;
        読み書きするバージョン.check読めるか(保存の形のバージョン::new(見出し.リリースバージョン, 見出し.開発バージョン))?;
        Ok(ron::de::from_bytes(バイト列)?)
    }
}
