//! バージョンの組を先に確認してから、保存した中身を読む。

use blitz_editor_core::{保存の内容, 保存の形のバージョン, 読み書きする保存の形のバージョン};
use blitz_timeline::{タイムライン, トラックの番号};
use serde::{Deserialize, Serialize};

use super::{タイムラインの検証Error, タイムラインの読み込みError, トラック素データ};

const 読み書きするバージョン: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::new(保存の形のバージョン::new(0, 0));

#[derive(Serialize, Deserialize)]
pub(super) struct タイムライン素データ {
    リリースバージョン: u32,
    開発バージョン: u32,
    中身: 中身素データ,
}

#[derive(Serialize, Deserialize)]
struct 中身素データ {
    トラックlist: Vec<トラック素データ>,
}

#[derive(Deserialize)]
struct バージョンの見出し {
    リリースバージョン: u32,
    開発バージョン: u32,
}

impl タイムライン素データ {
    pub(super) fn fromタイムライン(タイムライン: &タイムライン) -> Self {
        Self {
            リリースバージョン: 読み書きするバージョン.バージョン().リリースバージョン(),
            開発バージョン: 読み書きするバージョン.バージョン().開発バージョン(),
            中身: 中身素データ {
                トラックlist: タイムライン.トラックlist().iter().map(トラック素データ::fromトラック).collect(),
            },
        }
    }

    pub(super) fn try_intoタイムライン(self) -> Result<タイムライン, タイムラインの検証Error> {
        let トラックlist = self
            .中身
            .トラックlist
            .into_iter()
            .enumerate()
            .map(|(位置, トラック)| トラック.try_intoトラック(トラックの番号::from位置(位置)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(タイムライン::fromトラックlist(トラックlist))
    }

    pub(super) fn to保存の内容(&self) -> 保存の内容 {
        let mut バイト列 = serde_json::to_vec(self).unwrap_or_else(|理由| panic!("タイムライン素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        バイト列.push(b'\n');
        保存の内容::new(バイト列)
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, タイムラインの読み込みError> {
        let 見出し: バージョンの見出し = serde_json::from_slice(バイト列).map_err(jsonとして読めない失敗)?;
        読み書きするバージョン.check読めるか(保存の形のバージョン::new(見出し.リリースバージョン, 見出し.開発バージョン))?;
        serde_json::from_slice(バイト列).map_err(jsonとして読めない失敗)
    }
}

fn jsonとして読めない失敗(理由: serde_json::Error) -> タイムラインの読み込みError {
    タイムラインの読み込みError::JSONとして読めない { 説明: 理由.to_string() }
}
