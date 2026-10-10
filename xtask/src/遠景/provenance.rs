//! 採取1回の由来ファイル。担当するのは「契約の行・構築の由来・採取の旗・構図の実測を1つのファイルへ書くこと」である。
//! 受け取るのは採取条件と構築の由来と構図の実測、返すのは書き込みの成否である。
//!
//! 旗の行そのものの文字列と読み戻しは`capture_flags`が持つ。ここはファイルへ何をどの順で並べるかだけを決める。

#[path = "provenance/採取の旗def.rs"]
mod 採取の旗def;

pub(in crate::遠景) use 採取の旗def::採取の旗;

use crate::verify::遠景の検収のパス;

use super::error::{採取の読み取りError, 遠景構図の検収Error};
use super::plan::採取条件;

pub(super) fn try_由来を書く(置き場: &遠景の検収のパス, 条件: &採取条件, 由来: &crate::リリースビルド::構築の由来, 構図の実測: &str) -> Result<(), 遠景構図の検収Error> {
    let パス = 置き場
        .由来(&条件.名前.to_string())
        .map_err(|理由| 遠景構図の検収Error::採取を読めなかった(採取の読み取りError::名前をファイル名にできない { 名前: 条件.名前.to_string(), 理由 }))?;
    let mut 行一覧 = vec![format!("distant-view-contract=v1 {}", super::plan::計画を表示する())];
    行一覧.push(採取の旗::from採取条件(条件).to行());
    行一覧.extend(由来.注記一覧());
    行一覧.push(format!("view-measurement={構図の実測}"));
    パス.try_一時ファイル経由で書き込む(行一覧.join("\n").as_bytes()).map_err(|誤り| 遠景構図の検収Error::由来を書けなかった { パス: パス.clone(), 誤り })
}
