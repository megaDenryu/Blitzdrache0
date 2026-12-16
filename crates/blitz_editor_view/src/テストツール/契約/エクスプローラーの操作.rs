//! エクスプローラーを実際の部品で描画して、クリック・キー・ドラッグが発行する求めを調べる。

#[path = "エクスプローラーの操作/木を描く試験台.rs"]
mod 木を描く試験台;
use crate::エクスプローラーのパネルの求め;
use blitz_editor_core::プロジェクトの操作;
use egui::{Event, Key};
use 木を描く試験台::{中身, 左ボタン, 試験台};

type 試験結果 = Result<(), Box<dyn std::error::Error>>;

#[test]
fn 名前を押してf2で入力し決めてから初めて改名を頼む() -> 試験結果 {
    let mut 台 = 試験台::新規()?;
    台.押す("青")?;
    assert_eq!(台.木.場所().フォルダー().ok_or("選ばれていない")?.to斜線で区切った表記(), "青");
    台.キーを押す(Key::F2);
    台.描く(vec![Event::Text("海".into())]);
    assert!(台.木.take求めlist().is_empty());
    台.キーを押す(Key::Enter);
    assert!(matches!(台.木.take求めlist().as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::名前を変える(元, 名前))] if 元.to斜線で区切った表記() == "青" && 名前 == "海"));
    Ok(())
}

#[test]
fn 間を置いて押すと改名になりダブルクリックでは改名にならない() -> 試験結果 {
    for 間を置くか in [true, false] {
        let mut 台 = 試験台::新規()?;
        台.押す("赤")?;
        if 間を置くか {
            台.間を置く();
        }
        台.押す("赤")?;
        台.描く(vec![Event::Text("夕日".into())]);
        台.キーを押す(Key::Enter);
        let 求め = 台.木.take求めlist();
        assert_eq!(
            matches!(求め.as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::名前を変える(_, 名前))] if 名前 == "夕日"),
            間を置くか,
            "{求め:?}"
        );
    }
    Ok(())
}

#[test]
fn 作った行で直ちに名前を付けられ取り消しもできる() -> 試験結果 {
    for 取り消すか in [true, false] {
        let mut 台 = 試験台::新規()?;
        台.木.作った行で名前を付ける("新しいフォルダー".into());
        let _ = 台.木.take求めlist();
        台.木.中身を受ける(中身(&["青", "赤", "新しいフォルダー"])?);
        台.描く(vec![]);
        台.描く(vec![Event::Text("森".into())]);
        台.キーを押す(if 取り消すか { Key::Escape } else { Key::Enter });
        let 求め = 台.木.take求めlist();
        assert_eq!(求め.is_empty(), 取り消すか, "{求め:?}");
        if !取り消すか {
            assert!(matches!(求め.as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::名前を変える(_, 名前))] if 名前 == "森"));
        }
    }
    Ok(())
}

#[test]
fn 消すのを確かめるまで削除を頼まない() -> 試験結果 {
    for 消すか in [true, false] {
        let mut 台 = 試験台::新規()?;
        台.押す("青")?;
        台.キーを押す(Key::Delete);
        assert!(台.木.take求めlist().is_empty());
        台.押す(if 消すか { "消す" } else { "やめる" })?;
        let 求め = 台.木.take求めlist();
        assert_eq!(
            matches!(求め.as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::確認して消す(元))] if 元.to斜線で区切った表記() == "青"),
            消すか,
            "{求め:?}"
        );
    }
    Ok(())
}

#[test]
fn 別のフォルダーでドラッグを放す() -> 試験結果 {
    let mut 台 = 試験台::新規()?;
    let 元 = 台.位置("青")?;
    let 先 = 台.位置("赤")?;
    台.描く(vec![Event::PointerMoved(元), 左ボタン(元, true)]);
    台.描く(vec![Event::PointerMoved(元 + egui::vec2(10.0, 0.0))]);
    台.描く(vec![Event::PointerMoved(先)]);
    台.描く(vec![左ボタン(先, false)]);
    let 求め = 台.木.take求めlist();
    assert!(
        matches!(求め.as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::動かす(元, Some(親)))] if 元.to斜線で区切った表記() == "青" && 親.to斜線で区切った表記() == "赤"),
        "{求め:?}"
    );
    Ok(())
}

#[path = "エクスプローラーの操作/ファイルの行の試験.rs"]
mod ファイルの行の試験;
#[path = "エクスプローラーの操作/行を示す試験.rs"]
mod 行を示す試験;
