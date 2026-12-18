//! @contract @purpose @see 描画の出力の照合が読む報告の項目を、`[xtask]` で始まる行を読点で区切った片に限ることを守る。cargo の進行の表示などの行は、前の実行の残り具合で変わり、描画の結果と無関係である。
//! 参照: `xtask/src/描画の出力の照合/報告の項目def.rs` の冒頭の説明

use crate::描画の出力の照合::報告の項目def::報告の項目;

#[test]
fn 報告の項目は見出しで始まる行を読点で区切った片でありcargoの進行の表示などの行は含まない() {
    let 出力 = "[compile_assets] 焼き直したチャンク数=0\n[xtask] sky-lut成功: 生成パス4本、計器は0.13ms\n   Compiling blitz_app\n";
    let 項目: Vec<String> = 報告の項目::出力の文字列から抜き出す(出力).into_iter().map(|項目| 項目.文字列().to_string()).collect();
    assert_eq!(項目, vec!["[xtask] sky-lut成功: 生成パス4本".to_string(), "計器は0.13ms".to_string()]);
}
