//! 要求の本文上限より大きい既存の仕様データへの更新を確かめる。

use blitz_editor_core::編集できるファイル;

#[test]
fn 本文の上限を超えた文書も行を足して消せる() -> Result<(), Box<dyn std::error::Error>> {
    let 元 = crate::保存の形def::try_from保存の形の値(serde_json::json!([{
        "id": "sheet_1", "name": "実施結果", "unionName": "Result", "description": "", "valueObjects": [],
        "variants": [{
            "tag": "DefaultVariant", "columns": [{"key": "id", "type": "autoid"}, {"key": "画像", "type": "image"}],
            "rows": [{"id": "以前のID", "画像": "a".repeat(2 * 1024 * 1024)}, {"id": "No.002", "結果": "合格"}]
        }]
    }]))?;
    let 追記 = serde_json::from_str(r#"{"シート位置":0,"バリアント位置":0,"開始":2,"削除数":0,"挿入":[{"結果":"不合格"}]}"#)?;
    let 削除 = serde_json::from_str(r#"{"シート位置":0,"バリアント位置":0,"開始":1,"削除数":1,"挿入":[]}"#)?;
    let 追記後 = 元.checkコマンド(&crate::仕様データの置き換えCommand::行を差し替える(追記))?;
    let 削除後 = 追記後.checkコマンド(&crate::仕様データの置き換えCommand::行を差し替える(削除))?;
    let 部分変更 = serde_json::from_str(r#"[{"種類":"欄を置く","経路":[0,"variants",0,"rows",1],"キー":"結果","値":"再試験"}]"#)?;
    let 編集後 = 削除後.checkコマンド(&crate::仕様データの置き換えCommand::部分を変える(部分変更))?;
    let 行 = 編集後.シートlist()[0].バリアントlist()[0].行list();
    assert_eq!(行.len(), 2);
    assert_eq!(行[0]["画像"].len(), 2 * 1024 * 1024);
    assert_eq!(行[0]["id"], "No.001");
    assert_eq!(行[1]["id"], "No.002");
    assert_eq!(行[1]["結果"], "再試験");
    Ok(())
}
