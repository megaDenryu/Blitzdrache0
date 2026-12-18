//! @explain 仕様編集の読み取り要求。保存順の位置を添えて、表示する行とページ分割前の集計を返す。

use std::cmp::Ordering;
use std::collections::BTreeMap;

use blitz_spec_editing_core::仕様データ;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct 表示の指定 {
    シート位置: usize,
    バリアント位置: usize,
    絞り込み: Option<絞り込み>,
    並べ替え: Option<並べ替え>,
    集計列: Option<String>,
    #[serde(default)]
    開始: usize,
    件数: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct 絞り込み {
    列: String,
    値: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct 並べ替え {
    列: String,
    #[serde(default)]
    降順: bool,
}

pub(crate) fn try_行の表示と集計(ファイル: &仕様データ, 指定: Value) -> Result<Value, String> {
    let 指定: 表示の指定 = serde_json::from_value(指定).map_err(|失敗| 失敗.to_string())?;
    let シート = ファイル.シートlist().get(指定.シート位置).ok_or("シートの位置が範囲外")?;
    let バリアント = シート.バリアントlist().get(指定.バリアント位置).ok_or("バリアントの位置が範囲外")?;
    let 列の型 = |キー: &str| バリアント.カラムlist().iter().find(|列| 列.キー() == キー).map(|列| 列.型の名前()).ok_or_else(|| format!("列が無い: {キー}"));
    if let Some(条件) = &指定.絞り込み {
        列の型(&条件.列)?;
    }
    if let Some(列) = &指定.集計列 {
        列の型(列)?;
    }
    let mut 行: Vec<_> = バリアント
        .行list()
        .iter()
        .enumerate()
        .filter(|(_, 行)| 指定.絞り込み.as_ref().is_none_or(|条件| 行.get(&条件.列).is_some_and(|値| 値 == &条件.値)))
        .collect();
    if let Some(順) = &指定.並べ替え {
        let 数値列か = 列の型(&順.列)? == "number";
        行.sort_by(|(_, 左), (_, 右)| {
            let 順序 = 値を比べる(左.get(&順.列).map(String::as_str), 右.get(&順.列).map(String::as_str), 数値列か);
            if 順.降順 { 順序.reverse() } else { 順序 }
        });
    }
    let mut 値ごとの行数 = BTreeMap::new();
    if let Some(列) = &指定.集計列 {
        for (_, 行) in &行 {
            *値ごとの行数.entry(行.get(列).map(String::as_str)).or_insert(0usize) += 1;
        }
    }
    let mut 集計: Vec<_> = 値ごとの行数.into_iter().collect();
    集計.sort_by(|(左, _), (右, _)| 値を比べる(*左, *右, false));
    Ok(json!({
        "バリアントごとの行数": シート.バリアントlist().iter().map(|バリアント| json!({"タグ": バリアント.タグ(), "行数": バリアント.行list().len()})).collect::<Vec<_>>(),
        "一致した行数": 行.len(),
        "値ごとの行数": 集計.into_iter().map(|(値, 行数)| json!({"値": 値, "行数": 行数})).collect::<Vec<_>>(),
        "行": 行.into_iter().skip(指定.開始).take(指定.件数.unwrap_or(100).min(100)).map(|(位置, 値)| json!({"位置": 位置, "値": 値})).collect::<Vec<_>>(),
    }))
}

fn 値を比べる(左: Option<&str>, 右: Option<&str>, 数値列か: bool) -> Ordering {
    let (Some(左), Some(右)) = (左, 右) else {
        return 左.is_some().cmp(&右.is_some());
    };
    if 数値列か {
        let 数値 = |値: &str| 値.parse::<f64>().ok().filter(|値| 値.is_finite());
        match (数値(左), 数値(右)) {
            (Some(左), Some(右)) => return 左.partial_cmp(&右).unwrap_or(Ordering::Equal),
            (None, Some(_)) => return Ordering::Greater,
            (Some(_), None) => return Ordering::Less,
            (None, None) => {}
        }
    }
    左.encode_utf16().cmp(右.encode_utf16())
}
