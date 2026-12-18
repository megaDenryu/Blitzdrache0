//! @explain @purpose @rejected @contract @see 楽曲の読み書き。持つのは楽曲ディレクトリのパスだけであり、ほかの資源のパスには触れない。
//!
//! 一覧を保存先ディレクトリの数え上げで作り、見出しの台帳を別に持たないのは、台帳とファイルが食い違う瞬間を作らないためである。
//! 同じ理由で、保存先のファイル名と正本の中の名乗りが食い違うものは読み込み時にエラーとする
//! (参照: `_doc/設計/楽曲エディター.md`「判断6」)。

use blitz_file::{ディレクトリの中の項目, 拡張子, 絶対ファイルパス};

use super::jsonの入出力::{try_json構造体を保存する, try_json構造体を読む};
use super::編集データディレクトリdef::{楽曲ディレクトリのパス, 編集データディレクトリ};
use crate::resource::{楽曲, 楽曲ID, 読み込んだ楽曲の版};
use crate::storage::{保存要求Error, 正本ファイルのreadError};

/// @explain @coupled 楽曲の正本のファイルの拡張子。保存先の宣言の雛形(`{}.json`)と同じ拡張子である。
const 楽曲の正本の拡張子: 拡張子 = 拡張子::new("json");

#[derive(Clone)]
pub(super) struct 楽曲の保管係 {
    楽曲ディレクトリ: 楽曲ディレクトリのパス,
}

impl 楽曲の保管係 {
    pub(super) fn new(ディレクトリ: &編集データディレクトリ) -> Self {
        Self {
            楽曲ディレクトリ: ディレクトリ.楽曲ディレクトリのパス().clone(),
        }
    }

    pub(super) fn try_楽曲の一覧を読む(&self) -> Result<Vec<楽曲ID>, 正本ファイルのreadError> {
        let 保存先 = self.楽曲ディレクトリ.このディレクトリ();
        if !保存先.在るか() {
            return Ok(Vec::new());
        }
        let mut 名乗り一覧 = Vec::new();
        for 項目 in 保存先.try_中身を並べる()? {
            if let ディレクトリの中の項目::ファイル(ファイル) = 項目
                && ファイル.この拡張子を持つか(楽曲の正本の拡張子)
            {
                名乗り一覧.push(Self::try_parse楽曲idfromファイル名(&ファイル)?);
            }
        }
        名乗り一覧.sort();
        Ok(名乗り一覧)
    }

    /// @purpose @explain @see 保存済みのJSONは形式版の欄を持たない旧版のこともあるため、版を判別してから現在の形へ変換する
    /// (参照: `resource/music/version/mod.rs`)。
    pub(super) fn try_楽曲を読む(&self, 名乗り: &楽曲ID) -> Result<Option<楽曲>, 正本ファイルのreadError> {
        let ファイル = self.楽曲ディレクトリ.楽曲(名乗り).map_err(正本ファイルのreadError::名乗りからファイル名を作れない)?;
        let 読み込んだ版: Option<読み込んだ楽曲の版> = try_json構造体を読む(&ファイル)?;
        match 読み込んだ版.map(読み込んだ楽曲の版::try_into現在の形).transpose()? {
            Some(読んだ楽曲) if &読んだ楽曲.名乗り != 名乗り => Err(正本ファイルのreadError::名乗りとファイル名が食い違う {
                ファイル名: 名乗り.文字列().to_string(),
                名乗り: 読んだ楽曲.名乗り.文字列().to_string(),
            }),
            そのまま返す内容 => Ok(そのまま返す内容),
        }
    }

    pub(super) fn try_楽曲を検証して保存する(&self, データ: 楽曲) -> Result<(), 保存要求Error> {
        データ.check()?;
        let ファイル = self.楽曲ディレクトリ.楽曲(&データ.名乗り).map_err(保存要求Error::名乗りからファイル名を作れない)?;
        try_json構造体を保存する(&ファイル, &データ)
    }

    /// @contract @purpose @rejected @coupled 正本のファイル名が楽曲IDとして成り立たないときは飛ばさず拒む。飛ばすと、保存先に在る楽曲が一覧から
    /// 黙って消え、同じ名乗りで保存し直したときに既存の正本を上書きする。保存先に混ざったディレクトリと別の拡張子のファイルは、呼び出し側が先に飛ばす。
    fn try_parse楽曲idfromファイル名(ファイル: &絶対ファイルパス) -> Result<楽曲ID, 正本ファイルのreadError> {
        let 名乗りの文字列 = ファイル.拡張子を除いたファイル().名前の表記();
        楽曲ID::try_new(名乗りの文字列).map_err(|error| 正本ファイルのreadError::ファイル名を楽曲IDとして読めない {
            ファイル名: ファイル.名前の表記(),
            説明: error.to_string(),
        })
    }
}
