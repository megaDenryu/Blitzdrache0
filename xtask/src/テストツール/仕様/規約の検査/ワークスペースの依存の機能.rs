//! @contract @see ワークスペースの依存宣言の行を機能の台帳と突き合わせる検査が、機能を足して台帳が古い宣言を食い違いとして述べることと、1行で閉じていない宣言を違反にすることを確かめる。
//! 参照: `_doc/設計/部品カタログと接合点.md`「機械強制の手段」
//! 参照: `.claude/GlobalAI/rules/設計.md`「検査器は解析できなかった入力を黙って対象から外してはならない」

use std::path::Path;

use crate::conform::ワークスペースの依存の機能::内容から違反を集める;

/// @purpose 機能を足したのに台帳が古い宣言を食い違いとして述べることを確かめる。
/// 読み違えると、検査が黙って合格を返し、症状が出ない。
#[test]
fn 機能を足したのに台帳が古ければ食い違いとして述べる() {
    let 原文 = "[workspace.dependencies]\ngltf = { version = \"1\", features = [\"extras\", \"names\"] }\n";
    let 食い違い = 内容から違反を集める(Path::new("Cargo.toml"), 原文).iter().filter(|違反| 違反.説明.contains("gltfの機能一覧が台帳と違う")).count();
    assert_eq!(食い違い, 1, "機能を足したのに台帳が古いと食い違いを述べない");
}

/// @purpose 1行で閉じていない宣言を宣言でない行と区別することを確かめる。
/// 読み違えると、検査が黙って合格を返し、症状が出ない。
#[test]
fn 一行で閉じていない宣言は宣言でない行と区別する() {
    let 原文 = "[workspace.dependencies]\ngltf = { version = \"1\",\n";
    let 違反一覧 = 内容から違反を集める(Path::new("Cargo.toml"), 原文);
    assert!(
        違反一覧.iter().any(|違反| 違反.説明.contains("依存gltfの宣言が1行で閉じていない")),
        "宣言でない行として読み飛ばした: {:?}",
        違反一覧.iter().map(|違反| 違反.説明.clone()).collect::<Vec<_>>()
    );
}
