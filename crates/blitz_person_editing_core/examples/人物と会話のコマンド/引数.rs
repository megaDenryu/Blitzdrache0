//! 起動引数を解析し、どのコマンドを、どのプロジェクトのどの人物へ、どの出力の形で走らせるかを読み取る。
//! 相対パスは、利用者の作業ディレクトリを基準に絶対パスへ変換する。この入口で相対パスを絶対パスへ変換するのは、この1か所だけである。

use std::collections::BTreeMap;

use blitz_file::絶対ディレクトリパス;
use blitz_person_editing_core::人物の識別子;
use blitz_progress::{時間帯の名前, 章の名前};

pub(super) const 使い方: &str = "使い方: cargo xtask <check-people | judge-scenes | list-dialogue> --project <プロジェクトフォルダー> [引数] [--json]
  check-people   --project <フォルダー> [--json]  人物のフォルダーと進行の定義を読んで検査し、問題を全部並べる
  judge-scenes   --project <フォルダー> --chapter <章の名前> --time <時間帯の名前> [--person <キャラのID>] [--json]  章と時間帯で当たる場面と、話しかけられるかを人物ごとに出す
  list-dialogue  --project <フォルダー> [--person <キャラのID>] [--json]  人物ごと・場面ごとの会話の行と台詞の識別子を出す
  相対パスは、コマンドを走らせた場所を基準にする。--json を付けると、標準出力へ JSON の値を1つだけ書く。
  終了コード: 0 は成功、1 は検査の問題・判定できない・読めない、2 は引数の誤り。";

/// 出力の形とは、結果を人が読む文で出すか、JSON の値1つで出すかの選択のことである。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 出力の形 {
    人が読む,
    Json,
}

/// 共通の指定とは、3つのコマンドが共通で受け取る、プロジェクトフォルダーと出力の形と人物の絞り込みの組のことである。
pub(super) struct 共通の指定 {
    pub(super) プロジェクト: 絶対ディレクトリパス,
    pub(super) 出力: 出力の形,
    pub(super) 人物: Option<人物の識別子>,
}

/// コマンドとは、起動引数が指した3つのコマンドのどれかと、そのコマンドの指定のことである。
pub(super) enum コマンド {
    検査(共通の指定),
    判定 { 共通: 共通の指定, 章: 章の名前, 時間帯: 時間帯の名前 },
    台詞の一覧(共通の指定),
}

struct 引数の値 {
    値map: BTreeMap<String, String>,
    出力: 出力の形,
}

pub(super) fn try_parse引数list(引数list: &[String]) -> Result<コマンド, String> {
    let (名前, 残り) = 引数list.split_first().ok_or("コマンドの名前が指定されていない")?;
    let 受け付ける引数名list: &[&str] = match 名前.as_str() {
        "check-people" => &["--project"],
        "judge-scenes" => &["--project", "--chapter", "--time", "--person"],
        "list-dialogue" => &["--project", "--person"],
        _ => return Err(format!("不明なコマンド: {名前}")),
    };
    let mut 値 = try_parse残りの引数list(残り, 受け付ける引数名list)?;
    let 共通 = try_take共通の指定(&mut 値)?;
    match 名前.as_str() {
        "check-people" => Ok(コマンド::検査(共通)),
        "judge-scenes" => {
            let 章 = 章の名前::try_new(try_take必須の値(&mut 値.値map, "--chapter")?).map_err(|エラー| format!("--chapter: {エラー}"))?;
            let 時間帯 = 時間帯の名前::try_new(try_take必須の値(&mut 値.値map, "--time")?).map_err(|エラー| format!("--time: {エラー}"))?;
            Ok(コマンド::判定 { 共通, 章, 時間帯 })
        }
        _ => Ok(コマンド::台詞の一覧(共通)),
    }
}

fn try_parse残りの引数list(引数list: &[String], 受け付ける引数名list: &[&str]) -> Result<引数の値, String> {
    let (mut 値map, mut 出力) = (BTreeMap::new(), 出力の形::人が読む);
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
