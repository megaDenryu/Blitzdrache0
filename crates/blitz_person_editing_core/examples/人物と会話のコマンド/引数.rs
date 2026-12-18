//! @explain @contract 起動引数を解析し、どのコマンドを、どのプロジェクトのどの人物へ、どの出力の形で走らせるかを読み取る。
//! 相対パスは、利用者の作業ディレクトリを基準に絶対パスへ変換する。この入口で相対パスを絶対パスへ変換するのは、この1か所だけである。

use std::collections::BTreeMap;

use blitz_file::絶対ディレクトリパス;
use blitz_person_editing_core::人物の識別子;
use blitz_progress::{時間帯の名前, 章の名前};

use crate::コマンドの指定::{コマンドの指定, 共通の指定, 出力の形};
use crate::コマンド名::コマンド名;

/// @explain この関数は、引数の誤りのときに出す使い方の文を、コマンド名の全部から組み立てる。
pub(super) fn 使い方() -> String {
    let コマンド名の一覧 = コマンド名::全部.map(|名前| 名前.文字列()).join(" | ");
    let 説明の行 = コマンド名::全部.map(|名前| format!("  {}  {}", 名前.文字列(), 名前.引数と説明())).join("\n");
    format!(
        "使い方: cargo xtask <{コマンド名の一覧}> --project <プロジェクトフォルダー> [引数] [--json]\n{説明の行}\n  相対パスは、コマンドを走らせた場所を基準にする。--json を付けると、標準出力へ JSON の値を1つだけ書く。\n  終了コード: 0 は成功、1 は検査の問題・判定できない・読めない、2 は引数の誤り。警告は終了コードを変えない。"
    )
}

struct 引数の値 {
    値map: BTreeMap<String, String>,
    出力: 出力の形,
}

pub(super) fn try_parse引数list(引数list: &[String]) -> Result<コマンドの指定, String> {
    let (名前, 残り) = 引数list.split_first().ok_or("コマンドの名前が指定されていない")?;
    let コマンド = コマンド名::from文字列(名前).ok_or_else(|| format!("不明なコマンド: {名前}"))?;
    let mut 値 = try_parse残りの引数list(残り, コマンド.受け付ける引数名list())?;
    let 共通 = try_take共通の指定(&mut 値)?;
    match コマンド {
        コマンド名::検査 => Ok(コマンドの指定::検査(共通)),
        コマンド名::判定 => {
            let 章 = 章の名前::try_new(try_take必須の値(&mut 値.値map, "--chapter")?).map_err(|エラー| format!("--chapter: {エラー}"))?;
            let 時間帯 = 時間帯の名前::try_new(try_take必須の値(&mut 値.値map, "--time")?).map_err(|エラー| format!("--time: {エラー}"))?;
            Ok(コマンドの指定::判定 { 共通, 章, 時間帯 })
        }
        コマンド名::場面の表 => Ok(コマンドの指定::場面の表(共通)),
        コマンド名::台詞の一覧 => Ok(コマンドの指定::台詞の一覧(共通)),
    }
}

fn try_parse残りの引数list(引数list: &[String], 受け付ける引数名list: &[&str]) -> Result<引数の値, String> {
    let (mut 値map, mut 出力) = (BTreeMap::new(), 出力の形::人が読む文);
    let mut 残りの引数 = 引数list.iter();
    while let Some(引数名) = 残りの引数.next() {
        if 引数名 == "--json" {
            出力 = 出力の形::Json;
            continue;
        }
        if !受け付ける引数名list.contains(&引数名.as_str()) {
            return Err(format!("不明な引数: {引数名}"));
        }
        let 値 = 残りの引数.next().ok_or_else(|| format!("{引数名} の後に値が指定されていない"))?;
        if 値map.insert(引数名.clone(), 値.clone()).is_some() {
            return Err(format!("{引数名} が重複して指定されている"));
        }
    }
    Ok(引数の値 { 値map, 出力 })
}

fn try_take共通の指定(値: &mut 引数の値) -> Result<共通の指定, String> {
    let プロジェクト = 絶対ディレクトリパス::try_from起動引数(try_take必須の値(&mut 値.値map, "--project")?).map_err(|エラー| format!("--project: {エラー}"))?;
    let 人物 = 値.値map.remove("--person").map(|文字列| 人物の識別子::try_new(文字列).map_err(|エラー| format!("--person: {エラー}"))).transpose()?;
    Ok(共通の指定 {
        プロジェクト, 出力: 値.出力, 人物
    })
}

fn try_take必須の値(値map: &mut BTreeMap<String, String>, 引数名: &str) -> Result<String, String> {
    値map.remove(引数名).ok_or_else(|| format!("{引数名} が指定されていない"))
}
