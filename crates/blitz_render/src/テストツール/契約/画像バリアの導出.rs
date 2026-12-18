//! @see @explain バリア導出の純粋部分のテスト。
//! 参照: `_doc/設計/レンダーグラフ.md`「同期導出の規則」。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;

use super::パスリソース使用test準備::空のパス;
use crate::vulkan::graph::バリアの導出::calc差分;
use crate::vulkan::graph::パスリソース使用::パスリソース使用;
use crate::vulkan::graph::{バリアを導出する, 地点別バリア, 配置切り替え位置};
use crate::vulkan::graph::{前フレーム深度書き込み直後状態, 取得直後の色画像状態, 画像ハンドル, 画像用途};

#[test]
fn シーン描画から読み戻しコピー提示までの3パス列で期待通りのバリアが出る() {
    let カラー = 画像ハンドル::new(0, 0);
    let 深度 = 画像ハンドル::new(1, 0);

    let mut 初期状態 = HashMap::new();
    初期状態.insert(カラー, 取得直後の色画像状態());
    初期状態.insert(深度, 前フレーム深度書き込み直後状態());

    let パス列 = [
        パスリソース使用 {
            書き画像: &[(カラー, 画像用途::カラー出力), (深度, 画像用途::深度出力)],
            ..空のパス("シーン描画")
        },
        パスリソース使用 {
            読み画像: &[(カラー, 画像用途::転送元)],
            ..空のパス("読み戻しコピー")
        },
    ];
    let 最終用途 = [(カラー, 画像用途::提示)];

    let 結果 = バリアを導出する(&初期状態, &パス列, &最終用途);

    assert_eq!(結果.len(), 3, "パス数2 + グラフ終端で3地点になるはず");

    let シーン描画前 = &結果[0];
    assert_eq!(シーン描画前.地点, 配置切り替え位置::パスの前 { 名前: "シーン描画" });
    assert_eq!(シーン描画前.バリア一覧.len(), 2, "カラー・深度の両方が初回に配置が切り替わるはず");
    let カラーの配置切り替え = シーン描画前.バリア一覧.iter().find(|バリア| バリア.ハンドル == カラー).expect("カラーの配置切り替えが見つからない");
    assert_eq!(カラーの配置切り替え.前.layout, ash::vk::ImageLayout::UNDEFINED, "初回はUNDEFINEDから開始する");
    assert_eq!(カラーの配置切り替え.今.layout, ash::vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL);

    let コピー前 = &結果[1];
    assert_eq!(コピー前.地点, 配置切り替え位置::パスの前 { 名前: "読み戻しコピー" });
    assert_eq!(コピー前.バリア一覧.len(), 1, "コピー前はカラーのみ書き→読みで切り替わる");
    assert_eq!(コピー前.バリア一覧[0].ハンドル, カラー);
    assert_eq!(コピー前.バリア一覧[0].今.layout, ash::vk::ImageLayout::TRANSFER_SRC_OPTIMAL);

    let 終端 = &結果[2];
    assert_eq!(終端.地点, 配置切り替え位置::グラフ終端);
    assert_eq!(終端.バリア一覧.len(), 1, "終端はカラーのみ提示へ切り替える(深度は提示しない)");
    assert_eq!(終端.バリア一覧[0].今.layout, ash::vk::ImageLayout::PRESENT_SRC_KHR);
}

#[test]
fn 読みから読みでレイアウトが同じなら省略される() {
    let カラー = 画像ハンドル::new(0, 0);
    let mut 現在状態 = HashMap::new();
    現在状態.insert(カラー, 取得直後の色画像状態());

    // @explain 転送元へ一度切り替え、その後もう一度同じ転送元用途で使う(読み→読み・同一レイアウト)。
    let 一回目 = calc差分(&mut 現在状態, カラー, 画像用途::転送元);
    assert!(一回目.is_some(), "初回はUNDEFINEDからの切り替えなので発行される");

    let 二回目 = calc差分(&mut 現在状態, カラー, 画像用途::転送元);
    assert!(二回目.is_none(), "読み→読みでレイアウトが同一なら省略するはず");
}

#[test]
fn 差分がない地点はバリア一覧が空になる() {
    let カラー = 画像ハンドル::new(0, 0);
    let mut 初期状態 = HashMap::new();
    初期状態.insert(カラー, 取得直後の色画像状態());

    let パス列 = vec![空のパス("何もしないパス")];
    let 結果: Vec<地点別バリア> = バリアを導出する(&初期状態, &パス列, &[]);

    assert_eq!(結果.len(), 2);
    assert!(結果[0].バリア一覧.is_empty());
    assert!(結果[1].バリア一覧.is_empty());
}
