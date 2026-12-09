//! 人物定義の保存の形の全体。最上位に、枠の組(リリースバージョンと開発バージョン)と、区切りの名前をキーにした区切りを並べる。
//!
//! このクレートが定義している区切りだけを読み書きする。定義していない区切りは、読み飛ばし、名前だけを残す。書くときは、定義していない区切りを書かない。

use blitz_editor_core::{リリースバージョンの番号, 保存の内容, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use blitz_form_version_json::JSONの書き方;

use super::{
    RPGの会話素データ, つながり素データ, プロフィール素データ, 人物定義のreadError, 人物定義の書く形, 区切りの素データ, 定義した区切り, 最上位の区切りList, 見出し素データ, 読んだ人物定義
};
use crate::人物定義;

// 人物定義の枠が読み書きする保存の形のバージョン。
const 枠の組: 読み書きする保存の形のバージョン = 読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(0));

// 枠の組のキー。最上位の区切りの List には入れない。
const 枠の組のキー: [&str; 2] = ["リリースバージョン", "開発バージョン"];

pub(super) struct 人物定義素データ {
    見出し: 見出し素データ,
    プロフィール: Option<プロフィール素データ>,
    つながり: Option<つながり素データ>,
    rpgの会話: Option<RPGの会話素データ>,
    読み飛ばした区切りの名前list: Vec<String>,
}

impl 人物定義素データ {
    pub(super) fn from人物定義(定義: &人物定義) -> Self {
        Self {
            見出し: 見出し素データ::from見出し(定義.見出し()),
            プロフィール: プロフィール素データ::from人物のプロフィール(定義.プロフィール()),
            つながり: つながり素データ::from人物のつながり(定義.つながり()),
            rpgの会話: RPGの会話素データ::from人物のrpgの会話(定義.rpgの会話()),
            読み飛ばした区切りの名前list: Vec::new(),
        }
    }

    pub(super) fn to保存の内容(&self) -> 保存の内容 {
        let 書く形 = 人物定義の書く形::new(&self.見出し, self.プロフィール.as_ref(), self.つながり.as_ref(), self.rpgの会話.as_ref());
        let バイト列 = blitz_form_version_json::try_to_jsonバイト列(枠の組, &書く形, JSONの書き方::整形).unwrap_or_else(|理由| panic!("人物定義素データは JSON へ書ける(書けなかったのはバグである): {理由}"));
        保存の内容::new(バイト列)
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, 人物定義のreadError> {
        let 最上位 = blitz_form_version_json::try_parse_jsonバイト列::<最上位の区切りList, 人物定義のreadError>(枠の組, バイト列)?;
        Self::try_from最上位(最上位)
    }

    pub(super) fn try_into読んだ人物定義(self) -> Result<読んだ人物定義, 人物定義のreadError> {
        let mut 定義 = 人物定義::new(self.見出し.try_into見出し()?);
        if let Some(プロフィール) = self.プロフィール {
            定義 = 定義.withプロフィール(プロフィール.try_into人物のプロフィール()?);
        }
        if let Some(つながり) = self.つながり {
            定義 = 定義.withつながり(つながり.try_into人物のつながり()?);
        }
        if let Some(rpgの会話) = self.rpgの会話 {
            定義 = 定義.with_rpgの会話(rpgの会話.try_into人物のrpgの会話()?);
        }
        Ok(読んだ人物定義::new(定義, self.読み飛ばした区切りの名前list))
    }

    // 最上位の区切りを、定義した区切りは素データへ読み、定義していない区切りは名前だけを残す。
    fn try_from最上位(最上位: 最上位の区切りList) -> Result<Self, 人物定義のreadError> {
        let (mut 見出し, mut プロフィール, mut つながり, mut rpgの会話) = (None, None, None, None);
        let mut 読み飛ばした区切りの名前list = Vec::new();
        for (名前, 値) in 最上位.0 {
            if 枠の組のキー.contains(&名前.as_str()) {
                continue;
            }
            match 定義した区切り::find名前が一致する区切り(&名前) {
                Some(定義した区切り::見出し) => 見出し = Some(見出し素データ::try_parse値(値)?),
                Some(定義した区切り::プロフィール) => プロフィール = Some(プロフィール素データ::try_parse値(値)?),
                Some(定義した区切り::つながり) => つながり = Some(つながり素データ::try_parse値(値)?),
                Some(定義した区切り::RPGの会話) => rpgの会話 = Some(RPGの会話素データ::try_parse値(値)?),
                None => 読み飛ばした区切りの名前list.push(名前),
            }
        }
        let 見出し = 見出し.ok_or(人物定義のreadError::見出しが無い)?;
        Ok(Self {
            見出し,
            プロフィール,
            つながり,
            rpgの会話,
            読み飛ばした区切りの名前list,
        })
    }
}
