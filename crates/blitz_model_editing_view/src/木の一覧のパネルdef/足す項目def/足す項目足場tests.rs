// 足場テスト: 足す項目の押下が作るコマンドを、箱だけのプレハブへ当てると、ゲームオブジェクトと形が1つずつ増え(整理用と空の Transform付きは形が増えない)、1回の取り消しで戻り、保存して読み戻すと同じになること。見終えたら消す。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use blitz_editor_core::{保存できるファイル, 編集できるファイル};
use blitz_prefab_editing_core::{アセットの識別子, ゲームオブジェクトの識別子, プレハブ, プレハブCommand};

use super::足す項目;

fn 箱だけのプレハブ() -> プレハブ {
    プレハブ::from箱だけの形を持つゲームオブジェクト(アセットの識別子::from乱数())
}

fn 増える形の数(項目: 足す項目) -> usize {
    match 項目 {
        足す項目::整理用 | 足す項目::空のTransform付き => 0,
        足す項目::基本形(_) => 1,
    }
}

#[test]
fn 全部の項目が6つあり名前が決めた順に並ぶ() {
    let 名前list: Vec<&str> = 足す項目::全部().iter().map(足す項目::メニューの名前).collect();
    assert_eq!(名前list, vec!["整理用", "空の Transform付き", "箱", "円柱", "球", "平面"]);
}

#[test]
fn 各項目を当てると木と形が増え取り消しで戻り保存して読み戻すと同じになる() {
    for 項目 in 足す項目::全部() {
        let 前 = 箱だけのプレハブ();
        let コマンド = プレハブCommand::木(項目.try_calc足すコマンド(Some(ゲームオブジェクトの識別子::from番号(1)), &前).unwrap());
        let 確かめた = 前.checkコマンド(&コマンド).unwrap();
        let (後, 材料, _) = 前.clone().apply確かめた適用(確かめた).分解する();
        assert_eq!(後.木().ノードの数(), 前.木().ノードの数() + 1, "{項目:?}");
        assert_eq!(後.形map().iter().count(), 前.形map().iter().count() + 増える形の数(項目), "{項目:?}");
        assert_eq!(後.木().find子list(ゲームオブジェクトの識別子::根).unwrap().len(), 2, "{項目:?}");
        let (戻した後, _) = 後.clone().apply取り消しの材料(材料).分解する();
        // 識別子は使い回さないので、取り消しても次に発行する識別子は戻らない。ノードと形の表が戻ったかを見る。
        assert_eq!(戻した後.木().calc先行順の識別子list(), 前.木().calc先行順の識別子list(), "{項目:?}");
        assert_eq!(戻した後.形map().iter().count(), 前.形map().iter().count(), "{項目:?}");
        let 読み戻し = プレハブ::try_from保存の内容(&後.to保存の内容()).unwrap();
        assert_eq!(読み戻し, 後, "{項目:?}");
    }
}

#[test]
fn 基準が無いときは根の子の末尾へ足す() {
    let 前 = 箱だけのプレハブ();
    let コマンド = プレハブCommand::木(足す項目::整理用.try_calc足すコマンド(None, &前).unwrap());
    let (後, _, _) = 前.clone().apply確かめた適用(前.checkコマンド(&コマンド).unwrap()).分解する();
    let 子list = 後.木().find子list(ゲームオブジェクトの識別子::根).unwrap();
    assert_eq!(子list.last().copied(), Some(前.木().次に発行する識別子()));
}
