//! テクスチャ台帳の検査。同じ画像を指す複数のテクスチャIDを1枚へ重複除去すること、
//! 同じテクスチャIDが別の画像またはビュー契約で現れたら拒むことを固定する。

#![allow(clippy::unwrap_used)]

use crate::error::{レンダラーError, 材質資源表Error};
use crate::texture_material::テクスチャ用途;
use crate::vulkan::material_table::generation_build::try_資源表世代を構築する;
use crate::vulkan::material_table::generation_id::資源表世代ID;
use crate::vulkan::material_table::{image_id::画像ID, material_id::大域材質ID, pack_input::梱包対象材質, texture_id::テクスチャID, texture_spec::テクスチャ指定};
use crate::vulkan::material_variant::シェーディングモデル種別;

use super::fixture::検査用供給元;
use super::material_fixture::{余裕のあるレイアウト容量, 検査用素材, 画像を選んだ材質};

/// 正準の既定テクスチャが常に占める枚数。材質のテクスチャ枚数はこの枚数を引いて数える。
const 正準の既定テクスチャの枚数: usize = 4;

#[test]
fn 同じ画像を指す3つのテクスチャidを1枚へ重複除去する() {
    let 素材 = 検査用素材(テクスチャ用途::色);
    let mut 供給元 = 検査用供給元::常に成功する();
    let 材質一覧 = [画像を選んだ材質(1, 101, 7, &素材), 画像を選んだ材質(2, 102, 7, &素材), 画像を選んだ材質(3, 103, 7, &素材)];
    let 世代 = try_資源表世代を構築する(&mut 供給元, 資源表世代ID::最初(), 余裕のあるレイアウト容量(), &材質一覧).unwrap();
    assert_eq!(世代.画像枚数() - 正準の既定テクスチャの枚数, 1);
    assert_eq!(供給元.生存枚数(), 世代.画像枚数());
}

#[test]
fn 同じ画像でもビュー契約が違えば別のスロットにする() {
    let 色素材 = 検査用素材(テクスチャ用途::色);
    let 線形素材 = 検査用素材(テクスチャ用途::線形データ);
    let mut 供給元 = 検査用供給元::常に成功する();
    let ベースカラー = テクスチャ指定::new(テクスチャID::new(201), 画像ID::new(7), &色素材);
    let 金属粗さ = テクスチャ指定::new(テクスチャID::new(202), 画像ID::new(7), &線形素材);
    let 材質一覧 = [梱包対象材質::new(
        大域材質ID::new(1),
        シェーディングモデル種別::標準金属粗さPBR,
        [1.0, 1.0, 1.0, 1.0],
        0.0,
        1.0,
        [Some(ベースカラー), Some(金属粗さ), None, None, None, None, None, None],
        [1.0; 4],
    )];
    let 世代 = try_資源表世代を構築する(&mut 供給元, 資源表世代ID::最初(), 余裕のあるレイアウト容量(), &材質一覧).unwrap();
    assert_eq!(世代.画像枚数() - 正準の既定テクスチャの枚数, 2);
}

#[test]
fn 同じテクスチャidが別の画像を指したら拒む() {
    let 素材 = 検査用素材(テクスチャ用途::色);
    let mut 供給元 = 検査用供給元::常に成功する();
    let 材質一覧 = [画像を選んだ材質(1, 301, 7, &素材), 画像を選んだ材質(2, 301, 8, &素材)];
    let 結果 = try_資源表世代を構築する(&mut 供給元, 資源表世代ID::最初(), 余裕のあるレイアウト容量(), &材質一覧);
    assert!(matches!(結果, Err(レンダラーError::材質資源表不正(材質資源表Error::テクスチャIDの衝突 { テクスチャid: 301 }))));
}
