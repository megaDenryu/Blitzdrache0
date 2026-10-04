//! 間接照明の供給元とフレームの組み立ての方式の検査。天空の遠方環境を選ぶ世界が地形世界と間接照明の検収世界に
//! 限られること、履歴混合を選ぶ世界が動く個体を持たない地形世界だけであること、起動引数の上書きと組み合わせの失敗を固定する。
//! 空の固定は親が持つ。
//!
//! 空と分けるのは、背景を描くかどうかと表面へ届く照明の供給元とフレームの組み立てが独立の軸であり、片方の変更が
//! もう片方の検査を巻き込まないことをファイルの分かれ目で示すためである。

use blitz_engine::auto_exposure::露出方式;
use blitz_engine::local_visibility::拡散間接方式;
use blitz_engine::sky::{世界の間接照明の方式, 露出補正段};
use blitz_engine::temporal_reconstruction::時間再構成方式;
use blitz_render::深度プリパス方式;

use super::{世界の見え方, 起動引数から見え方を決める};
use crate::app::見え方の描画入力の組み立て::空中遠近合成の有無;
use crate::cli::起動引数エラー;
use crate::error::起動エラー;

/// 定数近似のままである世界の文字列。天空の遠方環境を選ぶ2つの世界の裏返しである。
const 定数近似の世界の名前一覧: [&str; 10] = [
    "quad",
    "helmet",
    "shadow_scene",
    "fox",
    "vegetation_cull",
    "instance_all_culled",
    "material_reload",
    "multi_material_two",
    "prop_wooden_crate",
    "prop_village",
];

#[test]
fn 天空の遠方環境を選ぶのは地形世界と間接照明の検収世界である() {
    for 文字列 in ["indirect_probe", "terrain_origin"] {
        assert_eq!(世界の見え方(文字列).空と照明と露出().間接照明の方式(), 世界の間接照明の方式::天空の遠方環境, "{文字列}");
    }
    for 文字列 in 定数近似の世界の名前一覧 {
        assert_eq!(世界の見え方(文字列).空と照明と露出().間接照明の方式(), 世界の間接照明の方式::定数近似, "{文字列}");
    }
}

#[test]
fn ヒストグラム自動露出と局所可視性補正を選ぶのは地形世界だけである() {
    for 文字列 in ["terrain_origin", "terrain_visual", "terrain_fox_tour"] {
        let 見え方 = 世界の見え方(文字列);
        assert_eq!(
            見え方.空と照明と露出().露出方式(),
            露出方式::ヒストグラム自動 {
                芸術的バイアス: 露出補正段::生成する(0.0).unwrap()
            },
            "{文字列}"
        );
        assert_eq!(見え方.フレームの組み立て().拡散間接方式(), 拡散間接方式::局所可視性補正付き環境, "{文字列}");
    }
    for 文字列 in ["quad", "fox", "indirect_probe"] {
        let 見え方 = 世界の見え方(文字列);
        assert_eq!(見え方.空と照明と露出().露出方式(), 露出方式::時刻別固定, "{文字列}");
        assert_eq!(見え方.フレームの組み立て().拡散間接方式(), 拡散間接方式::環境のみ, "{文字列}");
    }
}

#[test]
fn 履歴混合を選ぶのは動く個体を持たない地形世界だけである() {
    for 文字列 in ["terrain_origin", "terrain_visual"] {
        assert_eq!(世界の見え方(文字列).フレームの組み立て().時間再構成方式(), 時間再構成方式::履歴混合, "{文字列}");
    }
    for 文字列 in ["terrain_fox_tour", "terrain_editor_world", "quad", "helmet", "shadow_scene", "fox", "indirect_probe", "vegetation_cull"] {
        assert_eq!(世界の見え方(文字列).フレームの組み立て().時間再構成方式(), 時間再構成方式::使わない, "{文字列}");
    }
}

#[test]
fn 深度プリパスとポスト処理と空中遠近合成は全世界で組む側が既定である() {
    for 文字列 in ["terrain_origin", "indirect_probe", "quad"] {
        let フレーム = 世界の見え方(文字列).フレームの組み立て();
        assert_eq!(フレーム.深度プリパス方式(), 深度プリパス方式::使い色は近いか同値で比べる, "{文字列}");
        assert!(フレーム.ポスト処理を組むか(), "{文字列}");
        assert_eq!(フレーム.空中遠近合成(), 空中遠近合成の有無::合成する, "{文字列}");
    }
}

#[test]
fn 起動引数の上書きは地形世界のフレームの組み立てを落とす() {
    let 引数 = ["--scene", "terrain_origin", "--no-ssao", "--no-taa", "--no-post", "--depth-prepass", "none", "--no-aerial-composite"];
    let フレーム = 起動引数から見え方を決める(&引数).unwrap().フレームの組み立て();
    assert_eq!(フレーム.拡散間接方式(), 拡散間接方式::環境のみ);
    assert_eq!(フレーム.時間再構成方式(), 時間再構成方式::使わない);
    assert_eq!(フレーム.深度プリパス方式(), 深度プリパス方式::使わない);
    assert!(!フレーム.ポスト処理を組むか());
    assert_eq!(フレーム.空中遠近合成(), 空中遠近合成の有無::合成しない);
}

#[test]
fn 地形世界の補正と時間再構成を残したまま前提を外す指定は失敗する() {
    let 深度の誤り = 起動引数から見え方を決める(&["--scene", "terrain_origin", "--depth-prepass", "none"]);
    assert!(matches!(深度の誤り, Err(起動エラー::起動引数不正(起動引数エラー::局所可視性補正が深度プリパスを要る))));
    let ポスト処理の誤り = 起動引数から見え方を決める(&["--scene", "terrain_origin", "--no-post"]);
    assert!(matches!(ポスト処理の誤り, Err(起動エラー::起動引数不正(起動引数エラー::時間再構成がポスト処理を要る))));
    assert!(起動引数から見え方を決める(&["--scene", "quad", "--depth-prepass", "none", "--no-post"]).is_ok());
}
