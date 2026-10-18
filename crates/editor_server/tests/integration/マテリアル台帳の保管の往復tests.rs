//! `ファイル保管庫`のマテリアル台帳の保存往復テスト。
#![allow(clippy::unwrap_used)]
#![allow(non_snake_case)]

use editor_server::{プロジェクト保管庫, マテリアル台帳, マテリアル定義, 層割当};

fn 台帳例() -> マテリアル台帳 {
    マテリアル台帳 {
        マテリアル一覧: vec![
            マテリアル定義 {
                エンジン材質名: "grass_a".to_string(),
                識別色: "#2d5a27".to_string(),
            },
            マテリアル定義 {
                エンジン材質名: "dirt_a".to_string(),
                識別色: "#5c4033".to_string(),
            },
            マテリアル定義 {
                エンジン材質名: "rock_a".to_string(),
                識別色: "#64748b".to_string(),
            },
            マテリアル定義 {
                エンジン材質名: "sand_a".to_string(),
                識別色: "#d4b483".to_string(),
            },
        ],
        層割当: 層割当 {
            草: "grass_a".to_string(),
            泥: "dirt_a".to_string(),
            岩: "rock_a".to_string(),
            砂: "sand_a".to_string(),
        },
    }
}

#[test]
fn マテリアル台帳を保存して読み戻すと一致する() {
    let (_一時, 保管庫) = crate::common::保管庫を作る("material_board_roundtrip");
    保管庫.try_マテリアル台帳を検証して保存する(台帳例()).unwrap();
    assert_eq!(保管庫.try_マテリアル台帳を読む().unwrap(), Some(台帳例()));
}
