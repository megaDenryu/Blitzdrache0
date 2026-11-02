//! 資産生成系コマンドの一覧。担当するのは実行時アセット生成・
//! 検証用ソースアセット生成・生成物のソースアセットの取り揃えなどの7件である。
//! 引数の定義は、アセットを焼く4件を`生成の引数`が持つ。

#[path = "asset/生成の引数.rs"]
mod 生成の引数;

use super::entry::コマンド項目;

pub(super) const 一覧: &[コマンド項目] = &[
    コマンド項目::from引数定義(
        "実行時アセットの生成",
        "  compile-assets [ソースルート 出力ルート [世界名 [同居植生個体数]]]  ソースを検証して実行時形式を生成する(引数なしでchunk_worldをtarget/runtime_assetsへ、terrain_worldをtarget/terrain_assetsへ)",
        生成の引数::実行時アセットの生成の引数定義,
    ),
    コマンド項目::from引数定義(
        "アセットの監視再生成",
        "  watch-assets [ソースルート 出力ルート]  カタログのソース依存を監視し、変更時に実行時形式を再生成する",
        生成の引数::アセットの監視再生成の引数定義,
    ),
    コマンド項目::new(
        "検証用ソースアセットの生成",
        "  gen-source-assets  検証用ソースアセット(スモーク用quad・影検証シーン・材質境界シーン・板の世界・地形世界・植生世界の各25チャンク級)をassets/へ生成する",
    ),
    コマンド項目::new(
        "生成物のソースアセットの取り揃え",
        "  supply-source-assets  glTFが指す共有バッファ(.bin)はGitの追跡に入っていない生成物であり、欠けていれば生成器を起こしてassets/へ揃える(揃っていれば何もしない)",
    ),
    コマンド項目::from引数定義(
        "クソゲー1本目の地図生成",
        "  gen-game-map --seed <数>  クソゲー1本目の3×3チャンクのマップを乱数の種から作り、目印つきの地形と高さ場とキツネを実行時形式まで焼く",
        生成の引数::地図生成の引数定義,
    ),
    コマンド項目::new("標準サンプルの取得", "  fetch-assets     標準サンプル(DamagedHelmet・Fox)をassets/samples/へ取得する(curl.exe使用)"),
    コマンド項目::from引数定義(
        "大気の期待値の生成",
        "  gen-atmosphere-reference <precomputed_atmospheric_scatteringの作業コピー>  Bruneton 2017実装のCPU参照から大気の物理量の期待値を焼く(出典・手順・要るツールはgen_atmosphere_reference.rsの冒頭。Windows専用)",
        生成の引数::大気の期待値の生成の引数定義,
    ),
];
