//! 起動引数を解析し、どの実行時アセットで、どの章と時間帯を、どの出力の形で走らせるかを読み取る。
//! 相対パスは、利用者の作業ディレクトリを基準に絶対パスへ変換する。この入口で相対パスを絶対パスへ変換するのは、この1か所だけである。

use std::collections::BTreeMap;

use blitz_file::絶対ディレクトリパス;
use blitz_progress::{時間帯の名前, 章の名前};

use crate::コマンドの指定::{コマンドの指定, 出力の形};

/// この関数は、値を伴う引数の名前の全部を返す。`--json` は値を伴わないので含めない。
fn 値を伴う引数名list() -> &'static [&'static str] {
    &["--asset-root", "--chapter", "--time"]
}

/// この関数は、引数の誤りのときに出す使い方の文を返す。
pub(super) fn 使い方() -> String {
    "使い方: cargo xtask judge-scenes-in-game --asset-root <実行時アセットのフォルダー> --chapter <章の名前> --time <時間帯の名前> [--json]\n  実行時アセットのフォルダーは、bake-project の出力の下の「実行時アセット」である。相対パスは、コマンドを走らせた場所を基準にする。--json を付けると、標準出力へ JSON の値を1つだけ書く。\n  終了コード: 0 は出せた、1 はカタログか組を読めない・章か時間帯の名前が進行の定義に無い、2 は引数の誤り。".to_string()
}

pub(super) fn try_parse引数list(引数list: &[String]) -> Result<コマンドの指定, String> {
    let (mut 値map, 出力) = try_parse引数の文字列list(引数list)?;
    let 実行時アセット = 絶対ディレクトリパス::try_from起動引数(try_take必須の値(&mut 値map, "--asset-root")?).map_err(|エラー| format!("--asset-root: {エラー}"))?;
    let 章 = 章の名前::try_new(try_take必須の値(&mut 値map, "--chapter")?).map_err(|エラー| format!("--chapter: {エラー}"))?;
    let 時間帯 = 時間帯の名前::try_new(try_take必須の値(&mut 値map, "--time")?).map_err(|エラー| format!("--time: {エラー}"))?;
    Ok(コマンドの指定 { 実行時アセット, 章, 時間帯, 出力 })
}

fn try_parse引数の文字列list(引数list: &[String]) -> Result<(BTreeMap<String, String>, 出力の形), String> {
    let (mut 値map, mut 出力) = (BTreeMap::new(), 出力の形::人が読む文);
    let mut 残りの引数 = 引数list.iter();
    while let Some(引数名) = 残りの引数.next() {
        if 引数名 == "--json" {
            出力 = 出力の形::Json;
            continue;
        }
        if !値を伴う引数名list().contains(&引数名.as_str()) {
            return Err(format!("不明な引数: {引数名}"));
        }
        let 値 = 残りの引数.next().ok_or_else(|| format!("{引数名} の後に値が指定されていない"))?;
        if 値map.insert(引数名.clone(), 値.clone()).is_some() {
            return Err(format!("{引数名} が重複して指定されている"));
        }
    }
    Ok((値map, 出力))
}

fn try_take必須の値(値map: &mut BTreeMap<String, String>, 引数名: &str) -> Result<String, String> {
    値map.remove(引数名).ok_or_else(|| format!("{引数名} が指定されていない"))
}
