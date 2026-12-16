//! 表示範囲・フォーカス・選びをまたぐ操作を、名前を付け終わるところまで確かめる。

use super::{中身, 試験台, 試験結果};
use crate::{エクスプローラーのパネルの変更, エクスプローラーのパネルの求め};
use blitz_editor_core::プロジェクトの操作;
use egui::{Event, Key, Modifiers, PointerButton};

#[test]
fn 木の末尾の新しい行まで見える() -> 試験結果 {
    let mut 台 = 試験台::新規()?;
    let mut 列: Vec<_> = (0..100).map(|番号| format!("あ{番号}")).collect();
    列.push("最後の行".to_owned());
    台.木.中身を受ける(中身(&列.iter().map(String::as_str).collect::<Vec<_>>())?);
    台.描く(vec![]);
    assert!(台.位置("最後の行").is_err());
    台.木.作った行で名前を付ける("最後の行".into());
    for _ in 0..12 {
        台.描く(vec![]);
    }
    台.位置("取り直す")?;
    台.位置("プロジェクトの直下")?;
    台.位置("最後の行")?;
    台.描く(vec![Event::Text("新しい行".into())]);
    台.キーを押す(Key::Enter);
    assert!(matches!(台.木.take求めlist().as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::名前を変える(_, 名前))] if 名前 == "新しい行"));
    Ok(())
}

#[test]
fn 空のフォルダーを隠す絞り込みを外す() -> 試験結果 {
    let mut 台 = 試験台::新規()?;
    台.木.apply変更(エクスプローラーのパネルの変更::絞り込みを入力した("青".into()));
    台.木.作った行で名前を付ける("青".into());
    台.描く(vec![]);
    台.描く(vec![Event::Text("川".into())]);
    台.キーを押す(Key::Enter);
    assert!(matches!(台.木.take求めlist().as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::名前を変える(_, 名前))] if 名前 == "川"));
    Ok(())
}

#[test]
fn ほかの行を押しても入力が決まる() -> 試験結果 {
    let mut 台 = 試験台::新規()?;
    台.木.作った行で名前を付ける("赤".into());
    台.描く(vec![]);
    台.描く(vec![Event::Text("山".into())]);
    台.押す("青")?;
    assert!(matches!(台.木.take求めlist().as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::名前を変える(元, 名前))] if 元.to斜線で区切った表記() == "赤" && 名前 == "山"));
    Ok(())
}

#[test]
fn 右クリックで押した行の下にフォルダーを作る() -> 試験結果 {
    let mut 台 = 試験台::新規()?;
    台.押す("赤")?;
    let 位置 = 台.位置("青")?;
    let 右 = |押下| Event::PointerButton {
        pos: 位置,
        button: PointerButton::Secondary,
        pressed: 押下,
        modifiers: Modifiers::NONE,
    };
    台.描く(vec![Event::PointerMoved(位置), 右(true)]);
    台.描く(vec![右(false)]);
    台.描く(vec![]);
    台.描く(vec![]);
    台.押す("新しいフォルダー")?;
    assert!(matches!(台.木.take求めlist().as_slice(), [エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::フォルダーを作る(Some(親)))] if 親.to斜線で区切った表記() == "青"));
    Ok(())
}

#[test]
fn 削除の確認を取り消して絞り込みを編集するとき木の削除は効かない() -> 試験結果 {
    let mut 台 = 試験台::新規()?;
    台.押す("赤")?;
    台.キーを押す(Key::Delete);
    台.位置("消す")?;
    台.キーを押す(Key::Escape);
    台.位置("赤")?;
    台.押す("名前で絞り込む")?;
    台.キーを押す(Key::Delete);
    assert!(台.位置("消す").is_err());
    assert!(台.木.take求めlist().is_empty());
    Ok(())
}
