//! @explain @contract この解析は白リストと同じ読み取りを使い、読み取りが対応しない依存宣言を明示的な失敗にする。
//! TOML全体の構文検証は行わない。名前は二重引用符、依存は1行の文字列かインラインテーブルに限る。
//! インラインテーブルの `optional = true` は、feature で開く依存として別に集める(`[dependencies.x]` の表の形は今の解析と同じく読まない)。

use super::super::cargo設定ファイルの解析::{クレート名を取り出す, 依存名一覧を取り出す, 依存節の見出しか};

/// @explain パッケージ名と、宣言した依存の名前と、そのうち `optional = true` の依存の名前を返す。
pub(super) fn try_名前と依存を取り出す(内容: &str) -> Result<(String, Vec<String>, Vec<String>), String> {
    let mut 依存節か = false;
    let mut パッケージ節か = false;
    let mut 名前を読んだか = false;
    let mut featureで開く依存list = Vec::new();
    let mut 正規化した内容 = String::new();
    for (番号, 行) in 内容.lines().enumerate() {
        let 行 = 行.split_once('#').map_or(行, |(本文, _)| 本文).trim();
        if 行.is_empty() {
            continue;
        }
        let 失敗 = || format!("{}行目の宣言を読み取れない: {行}", 番号 + 1);
        if 行.starts_with('[') {
            if !行.ends_with(']') || 行.contains("dependencies.") {
                return Err(失敗());
            }
            依存節か = 依存節の見出しか(行);
            パッケージ節か = 行 == "[package]";
        } else if 依存節か || パッケージ節か {
            let Some((キー, 値)) = 行.split_once('=') else { return Err(失敗()) };
            let キー = キー.trim();
            let 値 = 値.trim();
            if 依存節か {
                if !名前として読めるか(キー) || !依存の値として読めるか(値) {
                    return Err(失敗());
                }
                if 任意の依存か(値) {
                    featureで開く依存list.push(キー.to_string());
                }
            } else if キー == "name" {
                if 名前を読んだか || !文字列として読めるか(値) {
                    return Err(失敗());
                }
                名前を読んだか = true;
            }
        }
        正規化した内容.push_str(行);
        正規化した内容.push('\n');
    }
    let Some(名前) = クレート名を取り出す(&正規化した内容).filter(|名前| 名前を読んだか && 名前として読めるか(名前)) else {
        return Err("パッケージ名が読み取れない".to_string());
    };
    Ok((名前, 依存名一覧を取り出す(&正規化した内容), featureで開く依存list))
}

fn 名前として読めるか(名前: &str) -> bool {
    !名前.is_empty() && 名前.chars().all(|文字| 文字.is_ascii_alphanumeric() || matches!(文字, '_' | '-'))
}

/// @explain インラインテーブルの項目に `optional = true` があるか。
fn 任意の依存か(値: &str) -> bool {
    let Some(項目一覧) = 値.strip_prefix('{').and_then(|値| 値.strip_suffix('}')) else { return false };
    項目一覧.split(',').filter_map(|項目| 項目.split_once('=')).any(|(キー, 値)| キー.trim() == "optional" && 値.trim() == "true")
}

fn 文字列として読めるか(値: &str) -> bool {
    値.len() >= 2 && 値.starts_with('"') && 値.ends_with('"') && !値[1..値.len() - 1].contains('"')
}

fn 依存の値として読めるか(値: &str) -> bool {
    if 文字列として読めるか(値) {
        return true;
    }
    let Some(項目一覧) = 値.strip_prefix('{').and_then(|値| 値.strip_suffix('}')) else { return false };
    // @contract 別名の依存はキーから実際のクレート名を読めないため、通過させない。
    !項目一覧.trim().is_empty()
        && 項目一覧.contains('=')
        && 項目一覧.split(',').all(|項目| !項目.trim().starts_with("package"))
        && !項目一覧.contains(['{', '}'])
        && 項目一覧.matches('"').count().is_multiple_of(2)
        && 項目一覧.matches('[').count() == 項目一覧.matches(']').count()
}
