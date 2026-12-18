//! @contract @explain 建物外形カタログのファイルが、未対応の形式のバージョンのとき型付きのエラーで拒まれることを確認する。

use crate::{建物外形カタログ, 建物外形カタログreadError};

// @see 参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断10」
#[test]
fn 未対応の形式のバージョンの建物外形カタログのファイルは読み込みが拒む() {
    let 一時 = crate::テストツール::一時プロジェクト::new("building_outline_catalog_unsupported_version");
    let ファイル = blitz_asset_compiler::建物外形カタログのファイル::fromリポジトリルート(一時.リポジトリルート().ディレクトリ());
    ファイル
        .ファイル()
        .try_親のディレクトリを作って一時ファイル経由で書き込む(serde_json::json!({ "形式版": 99, "建物定義一覧": [] }).to_string().as_bytes())
        .unwrap();

    let 結果 = 建物外形カタログ::try_ファイルから読み取る(ファイル.ファイル());

    assert!(matches!(結果, Err(建物外形カタログreadError::未対応の形式のバージョン { 実際: 99, .. })));
}
